//! The Issues rows of a setup whose "What <previous setup> leaves behind"
//! stock cannot be carried (#6300, UI audit #6292, group B). The setup
//! page shows a state word and "see Issues"; the reason and the way out
//! are here.
//!
//! The refusals are built once per input (the #2238 frame-cost rule in
//! `crates/ui/AGENTS.md`), not on each frame: the key holds, for each
//! setup in program order, what the carry reads of its record (stock
//! pick, alignment, the setup it is placed relative to) and the kind of
//! its machine, plus the edit revision for the rest (the machines
//! themselves, the datum chain). Only the page gate of the Note is read
//! on each frame.
//! Provenance: our own code; no HSMWorks material involved.

use std::sync::{Arc, Mutex};

use camcraft_app::setup_stock::{self, StockSource};
use camcraft_app::{setup, setup_mount};

use super::rows::{Fix, IssueRow, Level};
use crate::state::{SetupPage, State, UiTarget};

/// A setup whose carry the stock simulation refuses.
#[derive(Debug, PartialEq)]
pub(crate) struct Refusal {
    setup: String,
    prev: String,
    why: String,
    /// The setup takes the carried stock (so the program fails), not its own.
    taking: bool,
}

/// What a setup's carry reads of its record: pick, alignment, relative-to.
type Inputs = Option<(Option<StockSource>, Option<camcraft_app::schema::Location>, Option<String>)>;

/// What the refusals were built from.
#[derive(PartialEq)]
struct Key {
    docs: u64,
    setups: Vec<(String, Inputs, camcraft_app::machine::Kind)>,
}

impl Key {
    fn of(state: &State) -> Self {
        let w = &state.world;
        let setups = setup::names(w)
            .into_iter()
            .map(|n| {
                let inputs = setup_stock::carry_inputs(w, &n);
                let kind = setup_mount::kind_of_setup(w, Some(&n));
                (n, inputs, kind)
            })
            .collect();
        Self { docs: state.doc_version, setups }
    }
}

/// The one slot: the key, the refusals built from it, and how often they were built.
#[derive(Default)]
pub(crate) struct StockReasons {
    slot: Mutex<Option<(Key, Arc<Vec<Refusal>>)>>,
    #[cfg_attr(not(test), allow(dead_code))]
    builds: Mutex<usize>,
}

impl StockReasons {
    /// How many times the refusals were built (the counter test reads it).
    #[cfg(test)]
    pub(crate) fn builds(&self) -> usize {
        self.builds.lock().map_or(0, |n| *n)
    }
}

fn build(state: &State) -> Vec<Refusal> {
    let _span = crate::frame_cost::span("issues_stock_reasons");
    if let Ok(mut n) = state.checks_cache.stock.builds.lock() {
        *n += 1;
    }
    let w = &state.world;
    let mut out = Vec::new();
    for name in setup::names(w) {
        let (Some(prev), Some(why)) = (setup_stock::previous(w, &name), setup_stock::carry_refusal(w, &name)) else { continue };
        let taking = setup_stock::effective(w, &name) == Some(StockSource::FromPrevious);
        out.push(Refusal { setup: name, prev, why, taking });
    }
    out
}

/// The refusals of the document, from the cache while the key stands.
pub(crate) fn refusals(state: &State) -> Arc<Vec<Refusal>> {
    let key = {
        let _span = crate::frame_cost::span("issues_stock_key");
        Key::of(state)
    };
    match state.checks_cache.stock.slot.lock() {
        Ok(mut slot) => match slot.as_ref() {
            Some((k, r)) if *k == key => Arc::clone(r),
            _ => {
                let r = Arc::new(build(state));
                *slot = Some((key, Arc::clone(&r)));
                r
            }
        },
        Err(_) => Arc::new(build(state)),
    }
}

/// The reasons of the setups that take the carried stock: the stock
/// simulation says the same reason, and does not say it again.
pub(crate) fn taken_reasons(state: &State) -> Vec<String> {
    refusals(state).iter().filter(|r| r.taking).map(|r| r.why.clone()).collect()
}

/// A setup that takes the carried stock and cannot get it blocks the stock
/// simulation (Failed). A setup with its own stock gets a Note, but only
/// while its own Settings page is open.
pub(crate) fn rows(state: &State) -> Vec<IssueRow> {
    let list = refusals(state);
    let mut out = Vec::new();
    for r in list.iter() {
        let (name, prev, why) = (&r.setup, &r.prev, r.why.trim_end_matches('.'));
        let fix = Fix::ShowStockSource(name.clone());
        if r.taking {
            let cause = format!(
                "{name} takes what {prev} leaves behind, and the stock simulation cannot use it. {why}. \
                 To go on, choose \"Its own stock\" for this setup. \
                 You can also hold the part here the way {prev} holds it. A hold flipped over X or Y, or turned about Z, also works."
            );
            out.push(IssueRow { level: Level::Failed, cause, fix, op: None });
        } else if matches!(state.pane_target(), UiTarget::SetupNode(n, SetupPage::Settings) if n == *name) {
            let cause = format!("{name} cannot take what {prev} leaves behind. {why}.");
            out.push(IssueRow { level: Level::Note, cause, fix, op: None });
        }
    }
    out
}
