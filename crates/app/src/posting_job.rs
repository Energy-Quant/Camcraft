//! The post job (#7054 S3): a post checked on a copy of the document, off
//! the window's thread. [`in_window`] says which posts stay in the window,
//! [`check`] runs the post's own path on the copy with the write step left
//! out, and [`publish`] writes what passed. Only [`publish`] writes: the
//! worker gets a destination to name the files, never to write them.
//!
//! Provenance: our own code over our own post path; no HSMWorks material.

use super::super::{mounts, preview, write, PostedMount};
use super::{hold, leftover_files, per_op_by_setup, PerOpMode, PostedFile};
use crate::document_copy::{NotCopyable, Staged};
use crate::jobs::BeforeRun;
use flecs_ecs::prelude::World;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

#[path = "posting_job_inputs.rs"]
mod inputs;
#[path = "posting_job_destination.rs"]
mod destination;
pub use inputs::Inputs;
pub(crate) use inputs::using_script_snapshot;
pub(in crate::posting) use inputs::{snapshot_script, window_target};

/// The refusal of a check that panicked: visible, and nothing is written.
pub const STOPPED: &str = "post failed: the check stopped without a result (a bug; please report it)";

/// What a press of Post asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostRequest {
    /// The program file (`post_mounts`: one file for each mount).
    Program(PathBuf),
    /// One file per operation in `dir`, named after `program`.
    PerOp { dir: PathBuf, program: String },
}

impl PostRequest {
    /// The file or the folder that the post writes.
    #[must_use]
    pub fn target(&self) -> &Path {
        match self {
            Self::Program(path) => path,
            Self::PerOp { dir, .. } => dir,
        }
    }
}

/// Why a post runs in the window and not on the job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InWindow {
    /// It refuses before any long check, so there is nothing to wait for.
    Refuses,
    /// This cause; the status line says it.
    Because(String),
}

/// The posts that stay in the window (`None`: the job can take it): one
/// that refuses at once, and a native Agie job (its writer makes a folder
/// of controller files, not a program text).
#[must_use]
pub fn in_window(world: &World, request: &PostRequest) -> Option<InWindow> {
    match request {
        PostRequest::Program(_) => {
            if mounts::refuse_per_op(world, "one file per mount").and_then(|()| preview::option_conflicts(world)).is_err() {
                return Some(InWindow::Refuses);
            }
            hold::agie_one_mount(world).then(|| InWindow::Because("an Agie Wire EDM job".into()))
        }
        // The post refuses a destination that is no folder; the check does
        // not read the destination, so the window says it.
        PostRequest::PerOp { dir, .. } => (!dir.is_dir()).then_some(InWindow::Refuses),
    }
}

/// Preserve the synchronous refusal order when a waiting post must use
/// the window. A per-operation check here cannot publish anything.
pub fn early_refusal(world: &World, request: &PostRequest) -> Option<String> {
    match request {
        PostRequest::Program(_) => {
            mounts::refuse_per_op(world, "one file per mount").and_then(|()| preview::option_conflicts(world)).err()
        }
        PostRequest::PerOp { dir, program } if !dir.is_dir() => {
            per_op_by_setup(world, dir, program, None, PerOpMode::Check).err()
        }
        PostRequest::PerOp { .. } => None,
    }
}

/// A post that passed every check and is not written. Only [`check`] makes
/// one and only [`publish`] reads it.
#[derive(Debug)]
pub struct Unwritten {
    request: PostRequest,
    files: Files,
    started: crate::clock::Instant,
    inputs: Inputs,
}

#[derive(Debug)]
enum Files {
    Mounts(Vec<PostedMount>),
    PerOp(Vec<PostedFile>),
}

/// How a check ended.
#[derive(Debug)]
pub enum Checked {
    Passed(Unwritten),
    /// The post refuses, in its own words.
    Refused(String),
    /// The copy could not be made: no verdict on the program.
    NotCopied(NotCopyable),
}

/// Copy the staged document and run the whole post on the copy, with
/// nothing written. Call it on the worker. A panic is a refusal by name.
/// `before` runs first (tests hold or stop a job there).
#[must_use]
pub fn check(staged: Staged, request: PostRequest, before: Option<BeforeRun>) -> Checked {
    check_inner(staged, request, before, None)
}

/// Check using the exact inputs captured by the window at the press.
#[must_use]
pub fn check_with_inputs(staged: Staged, request: PostRequest, before: Option<BeforeRun>, inputs: Inputs) -> Checked {
    check_inner(staged, request, before, Some(inputs))
}

fn check_inner(staged: Staged, request: PostRequest, before: Option<BeforeRun>, inputs: Option<Inputs>) -> Checked {
    let checked = catch_unwind(AssertUnwindSafe(|| {
        if let Some(before) = before {
            before();
        }
        match staged.into_world() {
            Ok(copy) => copy.run(|world| run(world, request, inputs)).map_or_else(Checked::Refused, Checked::Passed),
            Err(why) => Checked::NotCopied(why),
        }
    }))
    .unwrap_or_else(|_| Checked::Refused(STOPPED.into()));
    if let Checked::Refused(why) = &checked {
        tracing::warn!("NC program not written: {why}");
    }
    checked
}

fn run(world: &World, request: PostRequest, inputs: Option<Inputs>) -> Result<Unwritten, String> {
    let started = crate::clock::Instant::now();
    let inputs = inputs.unwrap_or_else(|| Inputs::capture(world, &request));
    let files = inputs.with_scripts(|| match &request {
        PostRequest::Program(path) => mounts::post_mounts_with(world, path, false, None, None).map(Files::Mounts),
        PostRequest::PerOp { dir, program } => per_op_by_setup(world, dir, program, None, PerOpMode::Check).map(Files::PerOp),
    })?;
    Ok(Unwritten { request, files, started, inputs })
}

/// What [`publish`] wrote.
#[derive(Debug)]
pub enum Published {
    Mounts(Vec<PostedMount>),
    /// And the earlier files of this program that stay in the folder.
    PerOp(Vec<PostedFile>, Vec<PathBuf>),
}

/// Write a checked post as the post in the window writes it: every file or
/// none, and a failure keeps the previous files.
pub fn publish(post: Unwritten) -> Result<Published, String> {
    let ms = || crate::logging::elapsed_ms(post.started);
    match (post.files, &post.request) {
        (Files::Mounts(files), _) => {
            let targets = post.inputs.verify_outputs(&files.iter().map(|file| file.path.as_path()).collect::<Vec<_>>())?;
            match files.as_slice() {
                [only] => {
                    let [target] = targets.as_slice() else {
                        return Err("the checked post has no single resolved destination".to_owned());
                    };
                    write::write_one_to(&only.path, &only.posted.program, target, |new, target| std::fs::rename(new, target))?;
                    let (file, p) = (crate::logging::file_name(&only.path), &only.posted);
                    tracing::info!(%file, bytes = p.program.len(), ops = p.ops, lines = p.lines, ms = ms(), "NC program written");
                }
                many => {
                    let texts = many.iter().zip(targets).map(|(f, target)| (f.path.as_path(), f.posted.program.as_str(), Ok(target)));
                    write::write_all_to(texts, |new, target| std::fs::rename(new, target))?;
                    tracing::info!(files = many.len(), ms = ms(), "NC programs written, one per mount");
                }
            }
            Ok(Published::Mounts(files))
        }
        (Files::PerOp(files), request) => {
            let dir = request.target();
            if !dir.is_dir() {
                return Err(format!("{} is not a folder", dir.display()));
            }
            let texts: Vec<_> = files.iter().map(|f| (f.path.as_path(), f.posted.program.as_str())).collect();
            let targets = post.inputs.verify_outputs(&texts.iter().map(|(path, _)| *path).collect::<Vec<_>>())?;
            let texts = texts.into_iter().zip(targets).map(|((path, text), target)| (path, text, Ok(target)));
            write::write_all_to(texts, |new, target| std::fs::rename(new, target))?;
            let left = match request {
                PostRequest::PerOp { program, .. } => leftover_files(dir, program, &files),
                PostRequest::Program(_) => Vec::new(),
            };
            Ok(Published::PerOp(files, left))
        }
    }
}
