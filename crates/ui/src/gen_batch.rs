//! "Regenerate all stale" off the UI thread in the interactive app, as a
//! single Generate is (#2257, `crate::gen_worker`). The batch runs in
//! rounds (`RegenerateBatch`): each round is staged here, generated on a
//! worker and landed here, so the window keeps drawing, the progress
//! overlay shows, and Cancel works. The world is untouched between
//! frames; the whole batch lands as one undoable `RegenerateAll` at the
//! end, and only while its operations are unchanged since staging.
//! Provenance: our own code over std's mpsc and threads, the pattern of
//! `gen_worker.rs`; no HSMWorks material.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};

use camcraft_app::clock::Instant;
use camcraft_app::commands::{FinishedRound, RegenerateAll, RegenerateBatch, RegenerateRound};

use crate::gen_worker::GenProgress;
use crate::state::{ErrorScope, State};

/// The batch on the worker. Ephemeral UI state: never in the history
/// until the whole batch lands.
pub(crate) struct BatchRun {
    batch: RegenerateBatch,
    rx: Receiver<FinishedRound>,
    started: Instant,
    /// The running round's operations, for the overlay.
    label: String,
}

impl State {
    /// The status bar's "Regenerate all stale": on the worker when
    /// background generation is on, else here and now.
    pub(crate) fn regenerate_all(&mut self) {
        if !self.gen_jobs.background {
            let command = RegenerateAll::new(&self.world);
            self.land_regenerate_all(command);
            return;
        }
        if self.gen_jobs.busy() {
            self.refuse(
                ErrorScope::Operation,
                "regenerate all not started: a generation is running - try again when it ends".to_owned(),
            );
            return;
        }
        let batch = RegenerateBatch::new(&self.world);
        self.run_batch(batch, Instant::now());
    }

    /// Stage the next round and give it to a worker, or land the batch
    /// when no round is left.
    fn run_batch(&mut self, mut batch: RegenerateBatch, started: Instant) {
        loop {
            let Some(round) = batch.next_round(&self.world) else {
                let command = batch.finish(&self.world);
                self.land_regenerate_all(command);
                return;
            };
            let label = round_label(&round);
            let (tx, rx) = mpsc::channel();
            // The slot lets a failed spawn (no threads, as in the browser)
            // take the round back and run it here.
            let slot = Arc::new(Mutex::new(Some(round)));
            let worker_slot = Arc::clone(&slot);
            let spawned = std::thread::Builder::new().name("regenerate".into()).spawn(move || {
                let job = worker_slot.lock().ok().and_then(|mut s| s.take());
                if let Some(job) = job {
                    let _ = tx.send(job.finish());
                }
            });
            if spawned.is_ok() {
                self.gen_jobs.batch = Some(BatchRun { batch, rx, started, label });
                return;
            }
            match slot.lock().ok().and_then(|mut s| s.take()) {
                Some(round) => batch.land(round.finish()),
                None => {
                    self.refuse(
                        ErrorScope::Operation,
                        "regenerate all failed: the worker could not start - nothing was written".to_owned(),
                    );
                    return;
                }
            }
        }
    }

    /// Once a frame: land a finished round, then start the next one.
    pub(crate) fn poll_batch(&mut self) {
        let outcome = match &self.gen_jobs.batch {
            Some(run) => match run.rx.try_recv() {
                Ok(round) => Some(Some(round)),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(None),
            },
            None => None,
        };
        let Some(outcome) = outcome else { return };
        let Some(run) = self.gen_jobs.batch.take() else { return };
        let Some(round) = outcome else {
            self.refuse(
                ErrorScope::Operation,
                "regenerate all failed: the worker stopped without a result - nothing was written".to_owned(),
            );
            return;
        };
        if !run.batch.still_current(&self.world, &round) {
            self.refuse(
                ErrorScope::Operation,
                "regenerate all discarded: an operation changed while it ran - nothing was written; run it again"
                    .to_owned(),
            );
            return;
        }
        let mut batch = run.batch;
        batch.land(round);
        self.run_batch(batch, run.started);
    }

    /// The overlay's readout while the batch runs.
    #[must_use]
    pub(crate) fn batch_progress(&self) -> Option<GenProgress> {
        let run = self.gen_jobs.batch.as_ref()?;
        // #4444: a batch round has no live counter and installs no progress
        // sink; its name is the round's label, and no amount is shown.
        Some(GenProgress {
            name: run.label.clone(),
            label: run.label.clone(),
            index: 1,
            total: 1,
            secs: run.started.elapsed().as_secs_f64(),
            ..GenProgress::default()
        })
    }

    /// Write the batch through the history as one undo step, or say why
    /// nothing was written.
    fn land_regenerate_all(&mut self, command: RegenerateAll) {
        let skipped: Vec<String> = command.skipped().iter().map(|(name, err)| format!("{name}: {err}")).collect();
        if command.is_empty() {
            match command.skipped().first() {
                Some((name, err)) => {
                    self.refuse(ErrorScope::Operation, format!("nothing regenerated - {name}: {err}"));
                }
                None => *self.status = "nothing is stale".to_owned(),
            }
            return;
        }
        let n = command.regenerated();
        self.history.execute(&self.world, command);
        self.doc_version += 1;
        *self.status = if skipped.is_empty() {
            format!("regenerated {n} operation(s)")
        } else {
            format!("regenerated {n} operation(s); {} skipped - {}", skipped.len(), skipped.join("; "))
        };
    }
}

/// The overlay's name for a round: its one operation, or the first and a
/// count.
fn round_label(round: &RegenerateRound) -> String {
    let names: Vec<&str> = round.names().collect();
    match names.as_slice() {
        [] => "stale operations".to_owned(),
        [one] => (*one).to_owned(),
        [first, rest @ ..] => format!("{first} and {} more", rest.len()),
    }
}
