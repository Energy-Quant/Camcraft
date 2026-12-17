//! The Transfer operation in the posted stream (#4599 part b2): the part-transfer record at
//! the operation's place in the program, with the 1-based numbers of the two setups' work
//! spindles in the machine's list (`operation::transfer::stations`).
//!
//! Provenance: our own stream vocabulary (docs/CNC-INTERMEDIATE.md, `PART TRANSFER <from>
//! <to>` with its hand-off words, and `PART RELEASE`, #4599 part d).
//!
//! The section stays the stream's ordinary one. A transfer without a cut carries no move, and
//! the record stands before the section's end, as the parting operation's handoff does. A
//! transfer that owns its part-off cut (b3) carries the cut's moves. The blade approaches first;
//! the record stands before the cut's first feed move: steps 1 to 4 of the sequence (sync, grip
//! Z, clamp, seat check) come before step 5, the cut. Part d: the record carries the transfer's
//! numbers, and the release record (steps 6 to 8: sever check, withdraw, unload) stands right
//! after the cut's last feed move, so the blade's retract runs once the part has left (second
//! review of #4600). Between the two, a move past the cut's own Z extent toward the receiving
//! spindle is refused by name. Each section whose setup states its work spindle says so
//! (`PARAM WorkSpindle`), so the post can mirror the Z of a sub-spindle (decision 4.5).

use flecs_ecs::prelude::World;

use crate::operation::OpParams;
use crate::cl::MoveKind;
use crate::post::cnc::Record;
use crate::post::cnc_transfer::{HandOff, ReleaseRec};

/// Put the part-transfer record into a Transfer operation's section; other kinds pass.
///
/// # Errors
/// No machine on the op's setup, or a setup whose work spindle the machine does not list.
pub(super) fn insert(world: &World, name: &str, setup: Option<&str>, params: &OpParams, records: &mut Vec<Record>) -> Result<(), String> {
    let OpParams::Transfer(t) = params else {
        return Ok(());
    };
    let machine = crate::machine::of_setup(world, setup)
        .1
        .ok_or_else(|| format!("{name}: a transfer needs a machine with two work spindles; its setup has no machine mounted"))?;
    let (from, to) = crate::operation::transfer::stations(world, name, setup, t, &machine)?;

    // b3: with a cut, the receiving spindle grips after the blade's approach and before it cuts:
    // the record stands before the cut's first feed move, and the release (sever check,
    // withdraw) right after its last one, so the blade's retract runs once the part is gone
    // (second review of #4600). Without a cut, both stand before the section's end (b2).
    let cut = t.part_off.is_some();
    let at = if cut { first_feed(records).unwrap_or_else(|| section_end(records)) } else { section_end(records) };
    let hand = HandOff {
        sync_rpm: t.sync_rpm,
        phase_deg: t.phase_deg,
        pickoff_z: t.pickoff_z,
        grip: t.grip_length,
        seat_check: t.seat_check,
    };
    records.insert(at, Record::Transfer { from, to, hand: Some(hand) });
    let release =
        ReleaseRec { from, to, withdraw_z: t.withdraw_z, sever_check: t.sever_check, unload: t.unload, open_from: !cut };
    let end = match last_feed(records) {
        Some(i) if cut && i > at => i + 1,
        _ => section_end(records),
    };
    records.insert(end, Record::Release(release));
    if cut {
        gripped_moves(name, &records[at..end])?;
    }
    Ok(())
}

/// Whether a move record cuts (a feed or a plunge, straight or arc).
fn cuts(r: &Record) -> bool {
    matches!(r, Record::Move(m) if m.kind != MoveKind::Rapid)
}

fn first_feed(records: &[Record]) -> Option<usize> {
    records.iter().position(cuts)
}

fn last_feed(records: &[Record]) -> Option<usize> {
    records.iter().rposition(cuts)
}

/// The one rule for the blade while the receiving spindle grips the part (second review of
/// #4600): between the grip and the release no move of the stage-1 tool goes past the cut's own
/// Z extent toward the receiving spindle (+Z of stage 1), where its chuck stands. A move that
/// does is refused by name.
fn gripped_moves(name: &str, span: &[Record]) -> Result<(), String> {
    const TOL: f64 = 1e-6;
    let z_of = |r: &Record| match r {
        Record::Move(m) => Some(m.z),
        _ => None,
    };
    let Some(top) = span.iter().filter(|r| cuts(r)).filter_map(z_of).reduce(f64::max) else { return Ok(()) };
    match span.iter().filter_map(z_of).find(|z| *z > top + TOL) {
        Some(z) => Err(format!(
            "{name}: a move of the part-off goes to Z {z} while the receiving spindle grips the part, past the cut's own Z extent ({top}) toward the receiving spindle's chuck - the blade may leave the cut only in X until the release"
        )),
        None => Ok(()),
    }
}

/// The index of the section's end record (the stream's end when it has none).
fn section_end(records: &[Record]) -> usize {
    records.iter().rposition(|r| matches!(r, Record::Section { begin: false })).unwrap_or(records.len())
}

/// Name the section's work spindle when its setup states one (`PARAM WorkSpindle <id>`, before
/// the section opens). A setup that states none writes nothing: its stream is the one it was.
pub(super) fn work_spindle(world: &World, setup: Option<&str>, records: &mut Vec<Record>) {
    let Some(id) = crate::setup_spindle::of(world, setup) else {
        return;
    };
    let at = records.iter().position(|r| matches!(r, Record::Section { begin: true })).unwrap_or(0);
    records.insert(at, Record::Param { name: "WorkSpindle".into(), value: serde_json::json!(id) });
}

#[cfg(test)]
mod tests {
    use super::{gripped_moves, MoveKind, Record};
    use crate::cl::ArcPlane;
    use crate::post::cnc::MoveRec;

    fn mv(kind: MoveKind, x: f64, z: f64) -> Record {
        let feed = (kind != MoveKind::Rapid).then_some(0.075);
        Record::Move(MoveRec { kind, x, y: 0.0, z, feed, center: None, ccw: false, plane: ArcPlane::Xy, abc: None })
    }

    #[test]
    fn a_blade_move_past_the_cut_toward_the_receiving_spindle_is_refused_while_it_grips() {
        // A peck parting at Z-13: X-only retracts pass, a rapid to Z18.5 before the release is refused.
        let mut span =
            vec![mv(MoveKind::Feed, 11.0, -13.0), mv(MoveKind::Rapid, 12.1, -13.0), mv(MoveKind::Feed, 0.0, -13.0)];
        assert!(gripped_moves("T1", &span).is_ok());
        span.push(mv(MoveKind::Rapid, 12.1, 18.5));
        let err = gripped_moves("T1", &span).expect_err("refused");
        assert!(err.starts_with("T1:") && err.contains("Z 18.5") && err.contains("(-13)"), "{err}");
    }
}
