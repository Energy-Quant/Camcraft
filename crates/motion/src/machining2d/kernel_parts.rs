//! #4444 S6: the motion runner of the kernel's independent guide work.
//! The ring planner of the path kernel gives the full-width marks of each
//! ring index as one work item (`camcraft_pathkernel::guide::PartRunner`).
//! This runner runs the items on the shared pool through
//! [`crate::parallel::map_parts_with`]: at most the thread limit at one
//! time, in windows of at most two items per thread, with the caller's
//! cancel flag and progress sink on each worker, the results in input
//! order and the refusal of the lowest failing item. The browser build
//! (wasm32) runs the items serially on the caller's thread. No production
//! operation calls it yet (S7 does).
//!
//! Provenance: our own design (`docs/decisions/4444-motion-parts.md`, the
//! reviewed #4444 plan, slice S6). No vendor material consulted.

use std::sync::OnceLock;

use camcraft_pathkernel::guide::{GuideChoice, GuideSet, PartRunner, RingPlanner, WidthPart, WidthWork};
use camcraft_pathkernel::{KernelRegion, Refusal, Stage, Verdict};

use super::GenError;
use crate::parallel::{PART_PANICKED, map_parts_with};

/// The refusal reason that the runner gives the kernel when the caller's
/// cancel flag is set. [`ring_guide`] gives [`GenError::Cancelled`] then.
pub const PARTS_CANCELLED: &str = "the generation was cancelled";

/// The kernel refusal of a work item that panicked (the reason is the one
/// of [`crate::parallel`]).
pub const PARTS_PANICKED: &str = PART_PANICKED;

/// The items of one window for each thread: a window holds at most this
/// many items per thread. An item starts only when each item of the
/// windows before it is done, so the work in flight stays bounded and a
/// refusal skips the windows after it.
pub const WINDOW_PER_THREAD: usize = 2;

/// The marker error of a refused item inside one window; the refusal
/// itself is kept in the item's slot.
const REFUSED: &str = "a work item of the guide refused";

/// Runs the independent work of one guide call on the shared pool.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThreadedParts {
    threads: usize,
}

impl ThreadedParts {
    /// A runner with a thread limit: 0 is the size of the pool, 1 runs
    /// each item on the caller's thread.
    #[must_use]
    pub fn new(threads: usize) -> Self {
        Self { threads }
    }
}

fn stop() -> Refusal {
    Refusal::new(Stage::Guide, PARTS_CANCELLED)
}

/// The thread limit of the runner: 1 on the browser build (no threads),
/// else the limit (0: the size of the pool).
fn threads_for(limit: usize, wasm: bool) -> usize {
    if wasm { 1 } else { limit }
}

/// The number of items of one window for a thread limit in the current
/// pool (0: the size of the pool), at least one.
fn window_len(threads: usize) -> usize {
    let pool = if cfg!(target_arch = "wasm32") { 1 } else { rayon::current_num_threads().max(1) };
    let used = if threads == 0 { pool } else { threads.min(pool) };
    used.saturating_mul(WINDOW_PER_THREAD).max(1)
}

impl PartRunner for ThreadedParts {
    fn run<'c>(&self, n: usize, part: &WidthWork<'_, 'c>) -> Result<Vec<WidthPart<'c>>, Refusal> {
        crate::progress::expect(n);
        let threads = threads_for(self.threads, cfg!(target_arch = "wasm32"));
        let len = window_len(threads);
        let mut out = Vec::with_capacity(n);
        let mut start = 0;
        while start < n {
            let end = start.saturating_add(len).min(n);
            out.extend(self.window(threads, start..end, part)?);
            start = end;
        }
        Ok(out)
    }

    fn check(&self) -> Result<(), Refusal> {
        crate::cancel::check_inner().map_err(|_| stop())
    }
}

impl ThreadedParts {
    /// The items `range` through the shared pool, in input order.
    fn window<'c>(&self, threads: usize, range: std::ops::Range<usize>, part: &WidthWork<'_, 'c>) -> Result<Vec<WidthPart<'c>>, Refusal> {
        // (slot in this window, item of the guide)
        let items: Vec<(usize, usize)> = range.enumerate().collect();
        let slots: Vec<OnceLock<Refusal>> = items.iter().map(|_| OnceLock::new()).collect();
        let run = |&(slot, item): &(usize, usize)| -> Result<WidthPart<'c>, GenError> {
            crate::cancel::check_inner()?;
            match part(item) {
                Ok(done) => {
                    crate::progress::step();
                    Ok(done)
                }
                Err(r) => {
                    if let Some(s) = slots.get(slot) {
                        // Each slot is set once: by its own item only.
                        let _ = s.set(r);
                    }
                    Err(GenError::Invalid(REFUSED.to_owned()))
                }
            }
        };
        map_parts_with(threads, &items, run).map_err(|e| refusal_of(&e, &slots))
    }
}

/// The kernel refusal of a failed window: the refusal of its lowest failing
/// item, a cancel, or a panic.
fn refusal_of(e: &GenError, slots: &[OnceLock<Refusal>]) -> Refusal {
    match e {
        GenError::Cancelled => stop(),
        GenError::Invalid(m) if m == REFUSED => slots.iter().find_map(|s| s.get().cloned()).unwrap_or_else(|| Refusal::new(Stage::Guide, PARTS_PANICKED)),
        _ => Refusal::new(Stage::Guide, PARTS_PANICKED),
    }
}

/// The ring guide of `r` for `g`, its full-width marks run by a
/// [`ThreadedParts`] of `threads`. The guide is the one of
/// `RingPlanner::guide`, bit for bit, for each thread limit. A cancel flag
/// that is set when the guide ends gives [`GenError::Cancelled`] and no
/// guide, never a part of one (the flag is never cleared, so a cancel seen
/// by a work item is seen here too).
pub fn ring_guide(r: &KernelRegion, g: &GuideChoice, tol: f64, threads: usize) -> Result<Result<Verdict<GuideSet>, Refusal>, GenError> {
    let guide = RingPlanner.guide_parts(r, g, tol, &ThreadedParts::new(threads));
    crate::cancel::check_inner()?;
    Ok(guide)
}

#[cfg(test)]
#[path = "kernel_parts_tests.rs"]
mod tests;
