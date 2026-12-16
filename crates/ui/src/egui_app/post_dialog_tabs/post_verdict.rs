//! #7037: the Post dialog's one verification line. Its verdict is the
//! post hold itself (`posting::post_hold`: the whole post that the dialog
//! runs, with nothing written), so the dialog never says "Ready" for a
//! program the post refuses, and a check that did not run never reads
//! "passed". The line shows the word and a count only. The reasons are
//! Issues card rows (#6006, #6146, #6176): `issue_row` gives the hold's own
//! text to the card. This module only reports: the hold decides alone.
//! One reading serves both tabs and the card. It is kept while the Checks
//! rows' key (`checks_cache::Key`) and the dialog's inputs stand, so a
//! still frame runs no post (the frame-cost rule).
//! Provenance: our own code; no HSMWorks material involved.

use std::collections::BTreeMap;

use camcraft_app::post::options::OptionValue;
use camcraft_app::schema::{PostOptions, PostRef};
use camcraft_app::{model, posting, program_entry};
use egui::{RichText, Ui};

use crate::egui_app::colorvision::text_inks;
use crate::egui_app::issues_card::checks_cache::Key;
use crate::egui_app::issues_card::rows::{Fix, IssueRow, Level};
use crate::egui_app::post_dialog::PostDialogState;
use crate::operation_state::{OperationState, Word};
use crate::state::State;

/// What a press of Post would do with the program now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The hold lets the program through and every check ran.
    Passed,
    /// The hold lets the program through, but `checks` checks did not
    /// run. "Did not run" is never "passed".
    Partial { checks: usize },
    /// Not judged: `ops` operations have no current toolpath.
    NotRun { ops: usize },
    /// Not judged: the dialog has changes that Post applies first.
    Unapplied,
    /// The hold refuses, with `problems` problems.
    Failed { problems: usize },
}

impl Verdict {
    /// The word of the line.
    pub(crate) fn word(&self) -> &'static str {
        match self {
            Verdict::Passed => "passed",
            Verdict::Partial { .. } => "partial",
            Verdict::NotRun { .. } | Verdict::Unapplied => "not run",
            Verdict::Failed { .. } => "failed",
        }
    }

    /// Only a passed verdict lets an operation row say Ready.
    pub(crate) fn passed(&self) -> bool {
        matches!(self, Verdict::Passed)
    }

    /// The count after the word, in full words.
    pub(crate) fn count(&self) -> Option<String> {
        let n = |k: usize, one: &str, many: &str| format!("{k} {}", if k == 1 { one } else { many });
        match self {
            Verdict::Passed => None,
            Verdict::Partial { checks } => Some(n(*checks, "check did not run", "checks did not run")),
            Verdict::NotRun { ops } => Some(n(*ops, "operation not generated", "operations not generated")),
            Verdict::Unapplied => Some("apply the changes to check them".to_owned()),
            Verdict::Failed { problems } => Some(n(*problems, "problem", "problems")),
        }
    }
}

/// The verdict of a hold result. A refusal of a program with an
/// operation that has no current toolpath is "not run": the post was
/// refused before it judged that operation.
pub(crate) fn of_hold(state: &State, hold: &Result<Option<String>, String>) -> Verdict {
    match hold {
        Ok(None) => Verdict::Passed,
        Ok(Some(note)) => Verdict::Partial { checks: parts(note) },
        Err(why) => match unjudged(state) {
            0 => Verdict::Failed { problems: parts(why) },
            ops => Verdict::NotRun { ops },
        },
    }
}

/// How many items a hold line lists: the post joins them with "; "
/// after its "post blocked - " head.
fn parts(line: &str) -> usize {
    let body = line.strip_prefix("post blocked - ").unwrap_or(line);
    body.split("; ").filter(|p| !p.trim().is_empty()).count().max(1)
}

/// The program operations that have no current toolpath.
fn unjudged(state: &State) -> usize {
    let w = &state.world;
    program_entry::sequence(w)
        .into_iter()
        .filter(|(_, e)| model::is_operation(w, e) && !program_entry::is_entry(w, e))
        .filter(|(_, e)| !camcraft_app::active_program::is_suppressed(w, e))
        .filter(|(_, e)| matches!(OperationState::of(w, e).word, Word::Never | Word::Stale))
        .count()
}

/// The dialog's own inputs that Post applies before it posts.
#[derive(Clone, Debug, PartialEq)]
struct Inputs {
    setup: Option<String>,
    post: PostRef,
    options: PostOptions,
    values: BTreeMap<String, OptionValue>,
    reset_script: bool,
    number: String,
    comment: String,
}

impl Inputs {
    fn of(d: &PostDialogState) -> Self {
        Self {
            setup: d.setup_target.clone(),
            post: d.post.clone(),
            options: d.options,
            values: d.values.clone(),
            reset_script: d.reset_script,
            number: d.program_number.clone(),
            comment: d.program_comment.clone(),
        }
    }

    /// Compared in place, so a still frame clones nothing.
    fn same(&self, d: &PostDialogState) -> bool {
        self.setup == d.setup_target
            && self.post == d.post
            && self.options == d.options
            && self.values == d.values
            && self.reset_script == d.reset_script
            && self.number == d.program_number
            && self.comment == d.program_comment
    }
}

/// One reading: its inputs, the verdict and the hold's own text.
#[derive(Clone, Debug)]
struct Reading {
    key: Key,
    inputs: Inputs,
    verdict: Verdict,
    hold: Result<Option<String>, String>,
}

/// The last reading of the dialog.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cache(Option<Reading>);

impl Cache {
    /// The verdict, read again only when the document or the dialog's
    /// inputs changed. Changes that Post applies first (any input that
    /// differs from a freshly opened dialog) are not judged here: the line
    /// says so, and Apply makes them the document's.
    pub(crate) fn read(&mut self, state: &State, dlg: &PostDialogState) -> Verdict {
        let key = Key::of(state);
        let fresh = self.0.as_ref().is_some_and(|r| r.key == key && r.inputs.same(dlg));
        if !fresh {
            let _span = crate::frame_cost::span("post_verdict");
            // The dialog as it opens now is the document's own settings.
            let unapplied = !Inputs::of(&PostDialogState::open(state)).same(dlg);
            let (verdict, hold) = if unapplied {
                (Verdict::Unapplied, Ok(None))
            } else {
                let hold = posting::post_hold(&state.world, dlg.options.per_op);
                (of_hold(state, &hold), hold)
            };
            self.0 = Some(Reading { key, inputs: Inputs::of(dlg), verdict, hold });
        }
        self.0.as_ref().map_or(Verdict::Unapplied, |r| r.verdict.clone())
    }
}

/// The Issues card row of the open dialog's verdict: the hold's own
/// text, the one place where its reason is shown. None when a pressed
/// Post's refusal row stands, when another row (`rows`) already says the
/// not-run line, or when the verdict is not a judgement.
pub(crate) fn issue_row(state: &State, rows: &[IssueRow]) -> Option<IssueRow> {
    let dlg = state.post_dialog.as_ref()?;
    let r = dlg.verdict.0.as_ref()?;
    let setup = dlg.setup_target.clone().unwrap_or_default();
    let (level, cause) = match (&r.verdict, &r.hold) {
        (Verdict::Failed { .. }, Err(why)) if state.post_refusal.is_none() => {
            (Level::Failed, format!("The post refuses this program: {}.", why.trim_end_matches('.')))
        }
        (Verdict::Partial { .. }, Ok(Some(note))) if !rows.iter().any(|r| r.cause.contains(note.as_str())) => {
            (Level::Note, format!("The post lets this program through, but not every check ran: {}.", note.trim_end_matches('.')))
        }
        _ => return None,
    };
    Some(IssueRow { level, cause, fix: Fix::ChoosePost(setup), op: None })
}

/// The line, on both tabs: the word and a count. The reasons are in the
/// Issues card; "See Issues" opens it.
pub(crate) fn show(ui: &mut Ui, state: &mut State, v: &Verdict) {
    let inks = text_inks(ui, &state.session_prefs);
    let ink = match v {
        Verdict::Passed => None,
        Verdict::Failed { .. } => Some(inks.error),
        _ => Some(inks.warn),
    };
    let line = match v.count() {
        Some(c) => format!("Verification: {} - {c}", v.word()),
        None => format!("Verification: {}", v.word()),
    };
    ui.horizontal(|ui| {
        let text = RichText::new(line).strong();
        ui.label(match ink {
            Some(c) => text.color(c),
            None => text,
        });
        let issues = matches!(v, Verdict::Failed { .. } | Verdict::Partial { .. });
        if issues && crate::egui_app::layout::kit_button(ui, true, true, "See Issues").clicked() {
            state.issues_view.ask("");
        }
    });
    ui.separator();
}
