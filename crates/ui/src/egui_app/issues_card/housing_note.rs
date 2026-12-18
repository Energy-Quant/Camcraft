//! The spindle housing gap on the Checks rows (#7058). When the machine
//! states no spindle body (or no machine is mounted), the fixture laws ran
//! without the housing beside the workholding. The post gate and
//! verification say so in their not-judged line; the Collision and the
//! Fixture rows say it too, by the same line (`fixture_struck::
//! housing_not_judged`, which the app owns), and never read as passed.
//! Provenance: our own code; no HSMWorks material involved.

use super::checks::{Check, CheckRow, Verdict};

/// Put the housing line on the Collision and Fixture rows. A row that
/// would pass did not run in full: it reads "did not run", the line first
/// so a truncated row still shows it. A failed row stays failed and a row
/// that did not run keeps its cause; each gets the line as a note. A
/// Fixture row that is "partly checked" (#6372, a body was skipped) stays
/// "partly checked" with its cause, and gets the line as a note too.
pub(crate) fn apply(rows: &mut [CheckRow], line: Option<&str>) {
    let Some(line) = line else { return };
    for row in rows.iter_mut().filter(|r| matches!(r.check, Check::Collision | Check::Fixture)) {
        row.cause = if row.verdict == Verdict::Passed {
            row.verdict = Verdict::DidNotRun;
            format!("{}. {}", capitalised(line), row.cause)
        } else {
            format!("{} Note: {line}.", row.cause)
        };
    }
}

fn capitalised(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}
