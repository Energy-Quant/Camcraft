//! The Checks rows' cache (#5504, review of #5700; the #2238 frame-cost
//! rule in `crates/ui/AGENTS.md`). The machine's limit check walks every
//! move, so the rows are computed only when their inputs change. The key
//! is the inputs themselves, read cheaply each frame: for each operation
//! its name, state word, stored generation stamp, warning counts and the
//! live work offset the machine check judges it in (the WCS index, origin
//! and axis flips: `machine::check_ops` reads them, and moving the offset
//! changes no stamp); for each setup its machine; and the document's edit
//! revision (`doc_version`), so an edit to any other input the machine
//! check reads (tools, numbers, bodies, speeds) computes the rows again.
//! `doc_version` is never the key alone: a value that changes without an
//! edit still counts. `State` owns the cache (never a widget). The post
//! gate never reads it.
//! Provenance: our own code; no HSMWorks material.

use camcraft_app::operation::GenStamp;
use camcraft_app::{model, posting, program_entry, setup, setup_mount, setup_wcs_flip};

use super::checks::{self, CheckRow};
use crate::operation_state::{OperationState, Word};
use crate::state::State;

/// What the rows read of one operation.
#[derive(Clone, Debug, PartialEq)]
struct OpKey {
    name: String,
    word: Word,
    stamp: Option<GenStamp>,
    warnings: usize,
    refusing: usize,
    /// The work offset its travel is judged in: (index, origin), flips.
    wcs: (u32, [f64; 3]),
    flip: [bool; 3],
}

/// Everything the Checks rows read.
#[derive(Clone, Debug, PartialEq)]
struct Key {
    ops: Vec<OpKey>,
    machines: Vec<(String, Option<camcraft_app::machine::Machine>)>,
    /// The document's edit revision: the catch-all for the inputs that are
    /// not named above.
    docs: u64,
}

impl Key {
    fn of(state: &State) -> Self {
        let w = &state.world;
        let ops = program_entry::sequence(w)
            .into_iter()
            .filter(|(_, e)| model::is_operation(w, e) && !program_entry::is_entry(w, e))
            .map(|(name, e)| {
                let st = OperationState::of(w, &e);
                let op = model::operation_of(w, &e);
                let setup = op.as_ref().and_then(|o| o.setup.as_deref());
                OpKey {
                    name,
                    word: st.word,
                    stamp: op.as_ref().and_then(|o| o.stamp),
                    warnings: st.warnings,
                    refusing: st.refusing,
                    wcs: posting::wcs_context(w, setup),
                    flip: setup_wcs_flip::of_setup(w, setup),
                }
            })
            .collect();
        let names = setup::names(w);
        let ctxs: Vec<Option<&str>> = if names.is_empty() { vec![None] } else { names.iter().map(|n| Some(n.as_str())).collect() };
        let machines = ctxs.into_iter().map(|ctx| setup_mount::machine_of(w, ctx)).collect();
        Self { ops, machines, docs: state.doc_version }
    }
}

/// The cached rows and the inputs they were computed from.
#[derive(Default)]
pub(crate) struct ChecksCache {
    key: Option<Key>,
    rows: Vec<CheckRow>,
    /// The Stale rows' warning lines (#6185): the same owner, no new field
    /// on `State`.
    pub(crate) stale_lines: super::stale_lines::StaleLines,
    /// How many times the rows were computed (the counter test reads it).
    #[cfg_attr(not(test), allow(dead_code))]
    computed: usize,
}

impl ChecksCache {
    /// How many times the rows were computed.
    #[cfg(test)]
    pub(crate) fn computed(&self) -> usize {
        self.computed
    }
}

impl State {
    /// The Checks rows: from the cache while their inputs are unchanged.
    pub(crate) fn check_rows(&mut self) -> Vec<CheckRow> {
        let key = Key::of(self);
        if self.checks_cache.key.as_ref() != Some(&key) {
            let _span = crate::frame_cost::span("issues_checks");
            self.checks_cache.rows = checks::collect(self);
            self.checks_cache.key = Some(key);
            self.checks_cache.computed += 1;
        }
        self.checks_cache.rows.clone()
    }
}
