//! #6238: the Issues card rows of the post gate's stock-sim clause, before
//! Post. A gouge that only the stock simulation finds is stored on no
//! toolpath, so no operation row reports it; this row fails with the gate's
//! own text. A single identified operation opens from the row, while an
//! issue without a single target opens Checks. A line the simulation did
//! not judge is a Note row. The sim runs
//! only where the collision check would otherwise pass (every operation
//! judged, no stored hit: the Checks tab's rule), and one run, cached by the
//! Checks rows' key (`checks_cache`), serves the card and the Checks tab.
//! The post gate runs its own sim and never reads this cache.
//! Provenance: our own code; no HSMWorks material involved.

use std::sync::{Arc, Mutex};

use camcraft_app::posting::{self, NOT_JUDGED, SimClause};

use super::checks;
use super::checks_cache::Key;
use super::rows::{Fix, IssueRow, Level};
use crate::state::State;

/// The one cached sim reading: the key it was read at, and the clause, or
/// `None` where the collision check does not pass and the sim did not run.
#[derive(Default)]
pub(crate) struct SimRows {
    slot: Mutex<Option<(Key, Option<Arc<SimClause>>)>>,
    /// How many times the sim ran (the counter test reads it).
    #[cfg_attr(not(test), allow(dead_code))]
    runs: Mutex<usize>,
}

impl SimRows {
    /// How many times the sim ran.
    #[cfg(test)]
    pub(crate) fn runs(&self) -> usize {
        self.runs.lock().map_or(0, |n| *n)
    }
}

fn read(state: &State) -> Option<Arc<SimClause>> {
    if !checks::collision_passes(state) {
        return None;
    }
    let _span = crate::frame_cost::span("issues_sim");
    if let Ok(mut n) = state.checks_cache.sim.runs.lock() {
        *n += 1;
    }
    Some(Arc::new(posting::sim_clause(&state.world)))
}

/// The sim clause of the program as it stands, from the cache while the
/// Checks rows' inputs are unchanged; `None` where the collision check does
/// not pass (its own rows say why).
pub(crate) fn clause(state: &State) -> Option<Arc<SimClause>> {
    let key = Key::of(state);
    match state.checks_cache.sim.slot.lock() {
        Ok(mut slot) => match slot.as_ref() {
            Some((k, sim)) if *k == key => sim.clone(),
            _ => {
                let sim = read(state);
                *slot = Some((key, sim.clone()));
                sim
            }
        },
        Err(_) => read(state),
    }
}

/// The rows of one clause: the gate's refusal fails, a line the sim did
/// not judge is a note (said once, where the refusal does not already say it).
/// `taken` are the carry reasons that the stock row of a setup (#6300,
/// `stock_reasons`) already says: they are not said twice, and what only
/// this row says stays.
fn rows_of(sim: &SimClause, taken: &[String]) -> Vec<IssueRow> {
    let mut out = Vec::new();
    if let Some(p) = &sim.problem {
        let rest = taken.iter().find_map(|w| p.split_once(&format!("{w} - and ")).map(|(_, rest)| rest));
        let cause = match rest {
            Some(rest) => format!("The post gate refuses: {rest}. Nothing can be posted until it is fixed."),
            None => format!("The post gate refuses: {p}. Nothing can be posted until it is fixed."),
        };
        let fix = sim.operation.clone().map_or(Fix::ShowChecks, Fix::Open);
        out.push(IssueRow { level: Level::Failed, cause, fix, op: None });
    }
    if let Some(line) = &sim.not_judged
        && !sim.problem.as_deref().is_some_and(|p| p.contains(line.as_str()))
    {
        let line = line.strip_prefix(NOT_JUDGED).map_or(line.as_str(), |rest| rest.trim_start_matches(':').trim());
        let only_said_by_the_stock_row =
            taken.iter().any(|w| line.contains(w.as_str()) && !line.replace(w.as_str(), "").chars().any(char::is_alphanumeric));
        if !only_said_by_the_stock_row {
            let cause = format!("The stock simulation did not judge every line: {line}.");
            out.push(IssueRow { level: Level::Note, cause, fix: Fix::ShowChecks, op: None });
        }
    }
    out
}

/// Add the sim rows of the program.
pub(crate) fn collect(state: &State, out: &mut Vec<IssueRow>) {
    if let Some(sim) = clause(state) {
        out.extend(rows_of(&sim, &super::stock_reasons::taken_reasons(state)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_fails_and_a_line_not_judged_is_a_note() {
        let sim = SimClause {
            problem: Some("gouge: worst 1 mm".into()),
            not_judged: Some("note: carry engine".into()),
            operation: None,
        };
        let rows = rows_of(&sim, &[]);
        assert_eq!(rows.iter().map(|r| r.level).collect::<Vec<_>>(), [Level::Failed, Level::Note], "{rows:?}");
        assert!(rows[0].cause.contains("gouge: worst 1 mm"), "{rows:?}");
        assert!(rows[1].cause.contains("note: carry engine"), "{rows:?}");
        let line = format!("{NOT_JUDGED}: no stock");
        let refused = SimClause {
            problem: Some(format!("{line} - and Pocket1 is stale; refusing")),
            not_judged: Some(line),
            operation: None,
        };
        let rows = rows_of(&refused, &[]);
        assert_eq!(rows.len(), 1, "the refusal already says the line: {rows:?}");
        let note = rows_of(&SimClause { not_judged: Some(format!("{NOT_JUDGED}: no stock")), ..SimClause::default() }, &[]);
        assert_eq!(note.len(), 1, "{note:?}");
        assert_eq!(note[0].level, Level::Note);
        assert_eq!(note[0].cause, "The stock simulation did not judge every line: no stock.");
        assert!(rows_of(&SimClause::default(), &[]).is_empty());
    }

    /// #6300: a refusal that the stock row of a setup says is not said twice;
    /// what only the sim row says stays, and nothing is dropped without it.
    #[test]
    fn a_reason_of_the_stock_row_is_not_said_twice() {
        let why = "carrying 'A' into 'B': a turn".to_owned();
        let taken = [why.clone()];
        let line = format!("{NOT_JUDGED}: {why}");
        // The note says only the carry reason: the stock row has it.
        let only = SimClause { not_judged: Some(line.clone()), ..SimClause::default() };
        assert!(rows_of(&only, &taken).is_empty());
        assert_eq!(rows_of(&only, &[]).len(), 1, "no stock row: the note stays");
        // The note says more: it stays.
        let more = SimClause {
            not_judged: Some(format!("{line} and the Pocket1 path is stale")),
            ..SimClause::default()
        };
        assert_eq!(rows_of(&more, &taken).len(), 1);
        // The refusal keeps what only it says.
        let refused = SimClause {
            problem: Some(format!("{line} - and Pocket1 is stale, so nothing judged it; refusing")),
            not_judged: Some(line),
            operation: None,
        };
        let rows = rows_of(&refused, &taken);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].level, Level::Failed);
        assert!(rows[0].cause.contains("Pocket1 is stale") && !rows[0].cause.contains("a turn"), "{}", rows[0].cause);
        assert!(rows_of(&refused, &[])[0].cause.contains("a turn"), "no stock row: the whole refusal stays");
    }
}
