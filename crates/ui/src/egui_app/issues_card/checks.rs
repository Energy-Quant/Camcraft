//! The Checks tab of the Issues card (#5504, revD slice 10b): one row for
//! each check of the program - collision (tool, holder and rapids against
//! the part and the stock), machine travel, and fixture - with its result
//! as a glyph and a word: passed, failed, or did not run. "Did not run" is
//! never shown as passed: a check passes only when it judged every
//! operation (each has a current toolpath) and found nothing. The results
//! read the warnings that each generation stored on its toolpath (the same
//! laws the post gate runs) and the machine's limit check
//! (`posting::machine_checks`, the status line's machine vote). The post
//! gate itself stays the one binding verdict; this tab never lifts it.
//! Provenance: our own code, specced from the revD mockups of 2026-11-29
//! (our design notes); no HSMWorks material involved.

use camcraft_app::{model, program_entry};
use egui::{RichText, Ui};

use super::check_class::{CheckClass, class};
use crate::egui_app::colorvision;
use crate::egui_app::theme::Tokens;
use crate::operation_state::{OperationState, Word};
use crate::state::State;

/// The checks, in the order the tab lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Check {
    Collision,
    Travel,
    Fixture,
}

impl Check {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Check::Collision => "Collision",
            Check::Travel => "Machine travel",
            Check::Fixture => "Fixture",
        }
    }
}

/// A check's result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Passed,
    Failed,
    DidNotRun,
}

impl Verdict {
    /// The result as a word, never as a colour alone.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Verdict::Passed => "passed",
            Verdict::Failed => "failed",
            Verdict::DidNotRun => "did not run",
        }
    }

    pub(crate) fn glyph(self) -> &'static str {
        match self {
            Verdict::Passed => "\u{2714}",
            Verdict::Failed => "\u{2716}",
            Verdict::DidNotRun => "\u{25cb}",
        }
    }
}

/// One Checks row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CheckRow {
    pub(crate) check: Check,
    pub(crate) verdict: Verdict,
    /// What it found, or why it did not run.
    pub(crate) cause: String,
}

/// What the operations' toolpaths say: how many there are, how many have a
/// current path, and the operations whose path a check convicts.
#[derive(Default)]
struct Paths {
    ops: usize,
    current: usize,
    collision: Vec<String>,
    fixture: Vec<String>,
}

fn paths(state: &State) -> Paths {
    let w = &state.world;
    let mut p = Paths::default();
    for (name, e) in program_entry::sequence(w) {
        if !model::is_operation(w, &e) || program_entry::is_entry(w, &e) {
            continue;
        }
        p.ops += 1;
        let word = OperationState::of(w, &e).word;
        if !matches!(word, Word::UpToDate | Word::Review | Word::PostRefused) {
            continue;
        }
        // One exhaustive classification (`check_class`): every warning that
        // stops the post fails a row or leaves its operation unjudged.
        let (hit, fix, unjudged) = model::with_toolpath(w, &e, |tp| {
            let any = |c: CheckClass| tp.warnings.iter().any(|x| x.blocks_post() && class(x) == c);
            (any(CheckClass::Collision), any(CheckClass::Fixture), any(CheckClass::Unjudged))
        })
        .unwrap_or((false, false, false));
        if !unjudged {
            p.current += 1;
        }
        if hit {
            p.collision.push(name.clone());
        }
        if fix {
            p.fixture.push(name);
        }
    }
    p
}

/// "Contour1", "Contour1, Pocket1", "Contour1 and 3 more".
fn names(list: &[String]) -> String {
    match list {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a}, {b}"),
        [a, rest @ ..] => format!("{a} and {} more", rest.len()),
    }
}

/// Why a check that found nothing still did not judge everything, if so.
fn coverage(p: &Paths) -> Option<String> {
    if p.ops == 0 {
        Some("No operation to check.".to_owned())
    } else if p.current == 0 {
        Some("No operation has a current toolpath.".to_owned())
    } else if p.current < p.ops {
        Some(format!("{} of {} operations have no current toolpath.", p.ops - p.current, p.ops))
    } else {
        None
    }
}

fn from_hits(check: Check, hits: &[String], p: &Paths, what: &str) -> CheckRow {
    if !hits.is_empty() {
        return CheckRow { check, verdict: Verdict::Failed, cause: format!("{what} in {}.", names(hits)) };
    }
    match coverage(p) {
        Some(why) => CheckRow { check, verdict: Verdict::DidNotRun, cause: why },
        None => CheckRow { check, verdict: Verdict::Passed, cause: format!("Every operation judged; no {what}.") },
    }
}

/// The machine travel row: the machine's limit check over the program.
fn travel_row(state: &State, p: &Paths) -> CheckRow {
    let check = Check::Travel;
    let checks = camcraft_app::posting::machine_checks(&state.world);
    if checks.is_empty() {
        return CheckRow { check, verdict: Verdict::DidNotRun, cause: "No machine: the travel limits are not known.".to_owned() };
    }
    let (mut problems, mut notes) = (Vec::new(), Vec::new());
    for (_, c) in checks {
        match c {
            Ok(c) => {
                problems.extend(c.problems);
                notes.extend(c.notes);
            }
            Err(err) => return CheckRow { check, verdict: Verdict::Failed, cause: format!("The check refused: {err}.") },
        }
    }
    if let Some(first) = problems.first() {
        let more = if problems.len() > 1 { format!(" (+{} more)", problems.len() - 1) } else { String::new() };
        return CheckRow { check, verdict: Verdict::Failed, cause: format!("{first}{more}") };
    }
    // Each setup is judged against its own machine: a setup with none was
    // not judged, so the program's travel did not run for it.
    let (missing, setups) = setups_without_machine(state);
    if missing > 0 {
        let cause = format!("{missing} of {setups} setups have no machine: their travel was not checked.");
        return CheckRow { check, verdict: Verdict::DidNotRun, cause };
    }
    if let Some(why) = coverage(p) {
        return CheckRow { check, verdict: Verdict::DidNotRun, cause: why };
    }
    if !notes.is_empty() {
        return CheckRow { check, verdict: Verdict::DidNotRun, cause: format!("Within limits, but not judged: {}.", notes.join("; ")) };
    }
    CheckRow { check, verdict: Verdict::Passed, cause: "Every move is within the machine's limits.".to_owned() }
}

/// How many setups have no machine to judge them against, of how many (the
/// implicit setup counts as one). A named machine that did not load is no
/// machine: nothing judged that setup.
fn setups_without_machine(state: &State) -> (usize, usize) {
    let w = &state.world;
    let names = camcraft_app::setup::names(w);
    let ctxs: Vec<Option<&str>> = if names.is_empty() { vec![None] } else { names.iter().map(|n| Some(n.as_str())).collect() };
    let missing = ctxs.iter().filter(|ctx| camcraft_app::setup_mount::machine_of(w, **ctx).1.is_none()).count();
    (missing, ctxs.len())
}

/// The three rows, in order.
pub(crate) fn collect(state: &State) -> Vec<CheckRow> {
    let p = paths(state);
    let collision = from_hits(Check::Collision, &p.collision, &p, "collision");
    let travel = travel_row(state, &p);
    let fixture = if p.fixture.is_empty() && setups_without_machine(state).0 > 0 {
        CheckRow { check: Check::Fixture, verdict: Verdict::DidNotRun, cause: "No machine: no fixture to check against.".to_owned() }
    } else {
        from_hits(Check::Fixture, &p.fixture, &p, "fixture collision")
    };
    vec![collision, travel, fixture]
}

/// The tab's label: "Checks", or "Checks · 1 failed".
pub(crate) fn label(rows: &[CheckRow]) -> String {
    let failed = rows.iter().filter(|r| r.verdict == Verdict::Failed).count();
    if failed > 0 { format!("Checks \u{b7} {failed} failed") } else { "Checks".to_owned() }
}

/// Draw the Checks tab's rows.
pub(crate) fn draw(ui: &mut Ui, state: &State, rows: &[CheckRow], pal: &Tokens) {
    let inks = colorvision::text_inks(ui, &state.world);
    for row in rows {
        let ink = match row.verdict {
            Verdict::Passed => pal.text,
            Verdict::Failed => inks.error,
            Verdict::DidNotRun => inks.warn,
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} {}", row.verdict.glyph(), row.verdict.word())).color(ink).strong());
            ui.label(RichText::new(row.check.title()).color(pal.text).strong());
            let cause = egui::Label::new(RichText::new(row.cause.as_str()).color(pal.text_dim));
            let cause = if row.verdict == Verdict::Failed { cause.wrap() } else { cause.truncate() };
            ui.add(cause).on_hover_text(row.cause.as_str());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_passes_only_when_it_judged_every_operation() {
        let some = Paths { ops: 3, current: 2, ..Paths::default() };
        let all = Paths { ops: 3, current: 3, ..Paths::default() };
        let none = Paths::default();
        assert_eq!(from_hits(Check::Collision, &[], &some, "collision").verdict, Verdict::DidNotRun);
        assert_eq!(from_hits(Check::Collision, &[], &none, "collision").verdict, Verdict::DidNotRun);
        assert_eq!(from_hits(Check::Collision, &[], &all, "collision").verdict, Verdict::Passed);
        let hit = from_hits(Check::Collision, &["Pocket1".to_owned()], &some, "collision");
        assert_eq!(hit.verdict, Verdict::Failed, "a hit fails the check even when others did not run");
        assert!(hit.cause.contains("Pocket1"), "{hit:?}");
    }
}
