//! The rows of the Issues card (#5503, revD slice 10): one row for each
//! open issue of the document, each with its level, its cause in one
//! sentence and one fix. The operation rows read the one derived operation
//! state (#5488, `OperationState`), the same source as the Browser rows,
//! the Browser pill and the Properties band, so no two surfaces disagree.
//! A row only reports: the post gate decides alone, and a row that says
//! "failed" stays until the gate passes.
//! Provenance: our own code; no HSMWorks material involved.

use camcraft_app::{model, operation, program_entry, setup, setup_mount};

use crate::operation_state::{OperationState, Word};
use crate::state::State;

/// How much a row asks of the user, in the order the card lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level {
    /// The post refuses, or the tool law blocks the operation.
    Failed,
    /// The toolpath is older than its inputs.
    Stale,
    /// Current, with warnings to read before the post.
    Review,
    /// Information: a check that cannot run, an entry note.
    Note,
}

impl Level {
    /// The word beside the glyph: the level never shows as a colour alone.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Level::Failed => "failed",
            Level::Stale => "stale",
            Level::Review => "review",
            Level::Note => "note",
        }
    }
}

/// The one fix of a row: an existing command or the page that fixes the
/// cause. The card adds no command of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fix {
    /// Generate the operation again (`CommandKind::GenerateOperation`).
    Regenerate(String),
    /// Open the operation's page, where its Tool row is.
    ChooseTool(String),
    /// Open the operation's page, where its warnings are.
    Open(String),
    /// Open the setup's Machine page (`""`: the implicit setup).
    ChooseMachine(String),
    /// Open the "Post refused" details notice.
    ShowRefusal,
    /// Select the fixture, whose page says how its steel is judged.
    ShowFixture(String),
    /// #5955: open the "Import failed" notice again.
    ShowImportFailure,
}

impl Fix {
    /// The button's words.
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Fix::Regenerate(_) => "Regenerate",
            Fix::ChooseTool(_) => "Choose tool",
            Fix::Open(_) => "Show warnings",
            Fix::ChooseMachine(_) => "Choose machine",
            Fix::ShowRefusal => "Show refusal",
            Fix::ShowFixture(_) => "Show fixture",
            Fix::ShowImportFailure => "Show details",
        }
    }
}

/// One open issue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IssueRow {
    pub(crate) level: Level,
    /// The cause in one sentence.
    pub(crate) cause: String,
    pub(crate) fix: Fix,
}

impl IssueRow {
    /// The operation this row is about, when it is one's.
    pub(crate) fn operation(&self) -> Option<&str> {
        match &self.fix {
            Fix::Regenerate(n) | Fix::ChooseTool(n) | Fix::Open(n) => Some(n),
            Fix::ChooseMachine(_) | Fix::ShowRefusal | Fix::ShowFixture(_) | Fix::ShowImportFailure => None,
        }
    }
}

impl IssueRow {
    /// What the row is about, for its fields: the operation, the setup or
    /// the post. `None` for the implicit setup.
    pub(crate) fn subject(&self) -> Option<&str> {
        match &self.fix {
            Fix::Regenerate(n) | Fix::ChooseTool(n) | Fix::Open(n) => Some(n),
            Fix::ChooseMachine(s) => Some(s.as_str()).filter(|s| !s.is_empty()),
            Fix::ShowRefusal => Some("Post"),
            Fix::ShowFixture(n) => Some(n),
            Fix::ShowImportFailure => Some("Import"),
        }
    }

    /// A key that stays with the row between frames (its open state).
    pub(crate) fn key(&self) -> String {
        // The cause is part of the key: two rows can share a fix and a subject
        // (the reasons of one machine, #6300).
        format!("{}:{}:{}", self.fix.label(), self.subject().unwrap_or_default(), self.cause)
    }
}

fn row(level: Level, cause: String, fix: Fix) -> IssueRow {
    IssueRow { level, cause, fix }
}

/// The row of one operation, `None` when it needs nothing. A never
/// generated operation is no issue: generating it is the next step of the
/// work, and the Browser row says "never".
fn operation_row(state: &State, name: &str, e: &flecs_ecs::prelude::Entity) -> Option<IssueRow> {
    let w = &state.world;
    let st = OperationState::of(w, e);
    let name = name.to_owned();
    Some(match st.word {
        Word::Blocked => {
            let why = st.blocked.unwrap_or_else(|| "the tool law refuses it".to_owned());
            row(Level::Failed, format!("{name} failed: {why}"), Fix::ChooseTool(name))
        }
        Word::PostRefused => {
            let line = st.refusal_line().unwrap_or_default();
            row(Level::Failed, format!("{name}: the post refuses it - {line}."), Fix::Open(name))
        }
        // #4480: a refused generation stands as a failure of the operation,
        // with the generator's own reason; generating again is the fix.
        Word::Failed => {
            let why = st.failure.unwrap_or_else(|| "its generation was refused".to_owned());
            row(Level::Failed, format!("{name} failed: {why}"), Fix::Regenerate(name))
        }
        Word::Stale => {
            let why = operation::stale_reason(w, e).unwrap_or_else(|| "its inputs changed".to_owned());
            let count = st.warning_count_text();
            let tail = if count.is_empty() { String::new() } else { format!(" \u{b7} {count}") };
            let facts = format!("{} moves cached, not current{tail}", st.moves);
            // #6185: the band is the word alone; the warning lines and the
            // struck-fixture lines that it showed follow the cause here.
            let stamp = model::operation_of(w, e).and_then(|o| o.stamp);
            let lines = super::stale_lines::lines_of(state, &name, stamp, st.warnings, st.moves);
            let more: String = lines.iter().map(|l| format!("\n{l}")).collect();
            row(Level::Stale, format!("{name} is stale: {why}. The old path shows as not current ({facts}).{more}"), Fix::Regenerate(name))
        }
        Word::Review if st.warnings > 0 => {
            row(Level::Review, format!("{name} has {} to review.", st.warning_count_text()), Fix::Open(name))
        }
        Word::Review => row(Level::Note, format!("{name} has entry notes to review."), Fix::Open(name)),
        Word::Never | Word::UpToDate => return None,
    })
}

/// The rows of the setups: a setup without a machine.
fn setup_rows(state: &State, out: &mut Vec<IssueRow>) {
    let w = &state.world;
    let names = setup::names(w);
    let contexts: Vec<Option<&str>> =
        if names.is_empty() { vec![None] } else { names.iter().map(|n| Some(n.as_str())).collect() };
    let many = contexts.len() > 1;
    for ctx in contexts {
        let (path, machine) = setup_mount::machine_of(w, ctx);
        if machine.is_some() || !path.is_empty() {
            continue;
        }
        let which = match ctx {
            Some(n) if many => format!(" for {n}"),
            _ => String::new(),
        };
        let cause = format!("No machine{which}: travel and fixture checks did not run. They are not passed.");
        out.push(row(Level::Note, cause, Fix::ChooseMachine(ctx.unwrap_or_default().to_owned())));
    }
}

/// The rows of the fixtures that the gate judges by their bounding box
/// (#6185): the Browser row says only "box only", and the reason is here,
/// once. A fixture with a closed mesh is no issue.
fn fixture_rows(state: &State, out: &mut Vec<IssueRow>) {
    let states = state.fixture_mesh_states();
    let mut boxed: Vec<_> = states
        .iter()
        .filter(|(_, m)| matches!(m, camcraft_app::fixture_view::MeshState::BoxOnly(_)))
        .collect();
    boxed.sort_by(|a, b| a.0.cmp(b.0));
    for (name, mesh) in boxed {
        let cause = format!("{name} is {}.", mesh.detail());
        out.push(row(Level::Note, cause, Fix::ShowFixture(name.clone())));
    }
}

/// The row of a refused post, while its window stands.
fn refusal_row(state: &State) -> Option<IssueRow> {
    let r = state.post_refusal.as_ref()?;
    // The whole reason, its lines joined: a refusal is never cut to its
    // first line. A closing full stop goes, as the sentence adds its own.
    let whole = r.reason.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
    let whole = whole.trim_end_matches('.');
    let since = if r.doc_version == state.doc_version { "" } else { " The document has changed since." };
    Some(row(Level::Failed, format!("Post refused: {whole}. Nothing was written.{since}"), Fix::ShowRefusal))
}

/// #5955: the row of a failed import, until an import lands or the
/// document is switched.
fn import_row(state: &State) -> Option<IssueRow> {
    let f = state.import_failure.as_ref()?;
    Some(row(Level::Failed, f.cause(), Fix::ShowImportFailure))
}

/// Every open issue of the document, the most urgent first (program order
/// within one level).
pub(crate) fn collect(state: &State) -> Vec<IssueRow> {
    let w = &state.world;
    let mut out = Vec::new();
    out.extend(refusal_row(state));
    out.extend(import_row(state));
    for (name, e) in program_entry::sequence(w) {
        if model::is_operation(w, &e) && !program_entry::is_entry(w, &e) {
            out.extend(operation_row(state, &name, &e));
        }
    }
    // #6185: the cached lines of an operation that is no longer Stale go.
    let live: Vec<String> = out.iter().filter(|r| r.level == Level::Stale).filter_map(|r| r.subject().map(str::to_owned)).collect();
    state.checks_cache.stale_lines.retain(&live);
    setup_rows(state, &mut out);
    fixture_rows(state, &mut out);
    out.extend(super::machine_reasons::rows(state));
    out.sort_by_key(|r| r.level);
    out
}

/// The counts of each level: the pill's text and the tab's number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    /// Failed operations: blocked, post refused, or Failed (a stored
    /// generation failure, #4480). The Browser chip shows the first two as
    /// blocked and post refused, and Failed as its own "N failed" part.
    pub(crate) failed: usize,
    /// A standing "Post refused" window, its own item: it is not one more
    /// failed operation, and it is never left out of the pill.
    pub(crate) refused: usize,
    pub(crate) stale: usize,
    pub(crate) review: usize,
    pub(crate) notes: usize,
}

impl Counts {
    pub(crate) fn from_rows(rows: &[IssueRow]) -> Self {
        let mut c = Self::default();
        for r in rows {
            match r.level {
                Level::Failed if r.fix == Fix::ShowRefusal => c.refused += 1,
                Level::Failed => c.failed += 1,
                Level::Stale => c.stale += 1,
                Level::Review => c.review += 1,
                Level::Note => c.notes += 1,
            }
        }
        c
    }

    /// The counts of a fresh collect (tests; the pill reuses its own rows).
    #[cfg(test)]
    pub(crate) fn of(state: &State) -> Self {
        Self::from_rows(&collect(state))
    }

    pub(crate) fn total(self) -> usize {
        self.failed + self.refused + self.stale + self.review + self.notes
    }

    /// "1 failed · 1 refused · 1 stale · 1 note", or empty with no issue.
    pub(crate) fn text(self) -> String {
        let note = if self.notes == 1 { "note" } else { "notes" };
        [(self.failed, "failed"), (self.refused, "refused"), (self.stale, "stale"), (self.review, "to review"), (self.notes, note)]
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, word)| format!("{n} {word}"))
            .collect::<Vec<_>>()
            .join(" \u{b7} ")
    }
}
