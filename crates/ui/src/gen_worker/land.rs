//! #2257: a finished generation lands here, on the UI thread: through the
//! history as one undoable `GenerateOperation`, or as its refusal. #4480:
//! a refusal goes on the operation as a stored failure, so every surface
//! reads Failed. #5504: how a background job ended goes to the Jobs tab's
//! log (`ended`); a failure that no operation state records stays there.
//! Moved out of `gen_worker.rs` for its size; the code is unchanged apart
//! from the Jobs log.
//! Provenance: our own code; no HSMWorks material.

use camcraft_app::commands::{CommandError, GenerateOperation, RecordGenerationFailure};
use camcraft_app::{model, operation};

use super::{GENERATE_FAILED, Read};
use super::ended::job_end;
use crate::state::{ErrorScope, State};

impl State {
    /// Write a finished generation through the history, or show its
    /// refusal. A background result whose operation changed since it was
    /// staged is discarded, named.
    pub(super) fn land_generation(&mut self, name: &str, result: Result<GenerateOperation, CommandError>, background: bool, read: Read) {
        match result {
            Ok(command) if background && !command.still_current(&self.world) => {
                // #5504: no operation state records a discarded result, so
                // the Jobs tab keeps it until the operation generates again.
                self.gen_jobs.ended.fail(name, "the operation changed while it generated");
                self.refuse(
                    ErrorScope::Operation,
                    format!("generation of {name} discarded: the operation changed while it generated - generate it again"),
                );
            }
            Ok(command) => {
                self.history.execute(&self.world, command);
                self.doc_version += 1;
                let cache = model::find_by_name(&self.world, name).and_then(|e| model::toolpath_of(&self.world, &e));
                // The feed in the summary reads in the document's unit
                // (M1.1); the path itself is mm law, always.
                let unit = self.units();
                // #5488: the count and the refusal come from the one operation state.
                let os = model::find_by_name(&self.world, name).map(|e| crate::operation_state::OperationState::of(&self.world, &e));
                // #5504: a refused path stands in the Jobs tab from the
                // operation state; only a clean end is a short log item.
                if background && let Some(end) = job_end(os.as_ref()) {
                    self.gen_jobs.ended.push(name, end);
                }
                *self.status = match (cache, os) {
                    (Some(tp), Some(o)) => tp.path.status_summary_with(name, &o.status_warnings_text(), unit),
                    (Some(tp), None) => tp.path.status_summary(name, tp.warnings.len(), unit),
                    (None, _) => format!("generated {name}"),
                };
            }
            Err(err) => {
                // #4480: the failure goes on the operation, as one undo
                // step, so every surface reads Failed until an input
                // changes or a generation succeeds. No record when the
                // operation is gone or already records this failure.
                // First, so that the refusal below is taken against the
                // document with the record (it would retire otherwise).
                // A staged run records only against the inputs it read: an
                // edit while it ran leaves the new inputs untried (the
                // success path discards a stale result the same way).
                let record = match read {
                    Read::Now => RecordGenerationFailure::new(&self.world, name, &err),
                    Read::At(stamp) => RecordGenerationFailure::for_inputs(&self.world, name, &err, stamp),
                };
                if let Ok(record) = record {
                    self.history.execute(&self.world, record);
                    self.doc_version += 1;
                }
                // #5504: a failure that the operation does not record (its
                // inputs changed while it ran) stays in the Jobs tab.
                let recorded = model::find_by_name(&self.world, name)
                    .is_none_or(|e| operation::status_of(&self.world, &e) == operation::OpStatus::Failed);
                if !recorded {
                    self.gen_jobs.ended.fail(name, &err.to_string());
                }
                self.refuse(ErrorScope::Operation, format!("{GENERATE_FAILED} {err}"));
                // #261 part 2: where the generator refused, if it said.
                self.feedback_at = err.location().map(|p| [p.x, p.y, p.z]);
                // Part 3: the moves it had built, drawn as a ghost.
                self.feedback_ghost = err.ghost().cloned();
                crate::issues_view::tell_in_issues(self, name);
            }
        }
    }

    /// For tests: land `result` for `name` as a run that read the live
    /// inputs; `background` false is a foreground generation.
    #[cfg(test)]
    pub(crate) fn land_for_test(&mut self, name: &str, result: Result<GenerateOperation, CommandError>, background: bool) {
        self.land_generation(name, result, background, Read::Now);
    }
}
