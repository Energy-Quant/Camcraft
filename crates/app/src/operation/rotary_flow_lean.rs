//! Rotary Flow's lean or shift (#7342), judged at generate. The tool
//! lead/lag angles and the lateral shift (#6037) both pose the tool off
//! the radial, and the kernel would stack them: a lead leans it in the
//! plane the part turns in (as the shift does), a lag leans it out of
//! that plane. So an operation states a lean or a shift, never a lean
//! and a shift together; a project that states both is refused by name.
//! The page holds the same rule (`rotary_flow_lean` in the ui).
//!
//! On a machine with one rotary (a 4-axis table, or a spindle's C), the
//! only lean the machine makes is a turn about that rotary. A lag tilts
//! the tool toward the rotary axis, which no such turn reaches on any
//! pass, so the post would refuse its moves one by one: it is refused
//! here, by name, before a move is planned. A lead is left to the kernel
//! and the post as before: on a pass round the part it is a turn about
//! the rotary, and the post writes it.
//!
//! Provenance: our own parameter law (the reporter's decision on #7342);
//! no vendor material.

use crate::machine::AxisLimits;
use crate::machining2d::GenError;

/// The refusal of a project that states both a lean and a shift.
pub(crate) const BOTH: &str = "Rotary Flow: lead/lag and shift both set; pick one - the program takes a \
     tool lean or a lateral shift, never a lean and a shift together; set the lateral shift to 0, or set \
     the tool lead and lag angles to 0";

/// Refuses a lean that the operation or the machine cannot hold:
/// `lead`/`lag` in degrees, `shift` in mm, `machine` the mounted
/// machine's model and rotaries (None: no machine, nothing to judge).
pub(super) fn gate(lead: f64, lag: f64, shift: f64, machine: Option<&(String, Vec<AxisLimits>)>) -> Result<(), GenError> {
    let lean = lead != 0.0 || lag != 0.0;
    if !lean {
        return Ok(());
    }
    if shift != 0.0 {
        return Err(GenError::Invalid(BOTH.into()));
    }
    let Some((model, rotaries)) = machine else {
        return Ok(());
    };
    let [one] = rotaries.as_slice() else {
        return Ok(());
    };
    if lag == 0.0 {
        return Ok(());
    }
    Err(GenError::Invalid(format!(
        "Rotary Flow: {model} has one rotary ({}), and a tool lag angle of {lag:.3} deg tilts the tool \
         across the feed, toward the rotary axis - no turn about the rotary reaches that pose, and its post \
         cannot write it; set the lag to 0 (a lead, or a lateral shift, leans the tool about the rotary), \
         or mount a machine with a second rotary",
        one.name
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rotary(name: &str) -> AxisLimits {
        AxisLimits { name: name.into(), rotary: true, axis: Some([1.0, 0.0, 0.0]), ..AxisLimits::default() }
    }

    fn refusal(r: Result<(), GenError>) -> String {
        match r {
            Err(GenError::Invalid(m)) => m,
            other => panic!("expected a refusal by name, got {other:?}"),
        }
    }

    #[test]
    fn a_lean_and_a_shift_both_set_are_refused_by_name_on_any_machine() {
        let five = ("5-axis".to_owned(), vec![rotary("A"), rotary("C")]);
        for (lead, lag) in [(5.0, 0.0), (0.0, -3.0), (2.0, 2.0)] {
            for m in [None, Some(&five)] {
                let msg = refusal(gate(lead, lag, 1.0, m));
                assert!(msg.contains("lead/lag and shift both set; pick one"), "{msg}");
            }
        }
    }

    #[test]
    fn one_alone_passes_on_a_machine_with_two_rotaries_or_none() {
        let five = ("5-axis".to_owned(), vec![rotary("A"), rotary("C")]);
        for m in [None, Some(&five)] {
            assert!(gate(10.0, 0.0, 0.0, m).is_ok());
            assert!(gate(0.0, 10.0, 0.0, m).is_ok());
            assert!(gate(0.0, 0.0, 1.5, m).is_ok());
            assert!(gate(0.0, 0.0, 0.0, m).is_ok());
        }
    }

    #[test]
    fn a_one_rotary_machine_refuses_a_lag_at_generate_and_takes_a_lead_or_a_shift() {
        let four = ("Tormach 770MX".to_owned(), vec![rotary("A")]);
        for (lead, lag) in [(0.0, 4.0), (5.0, 4.0)] {
            let msg = refusal(gate(lead, lag, 0.0, Some(&four)));
            assert!(msg.contains("Tormach 770MX has one rotary (A)") && msg.contains("lag angle of 4.000"), "{msg}");
            assert!(msg.contains("toward the rotary axis") && !msg.contains("lead angle"), "{msg}");
        }
        assert!(gate(2.0, 0.0, 0.0, Some(&four)).is_ok(), "a lead is left to the kernel and the post");
        assert!(gate(0.0, 0.0, 1.0, Some(&four)).is_ok());
    }
}
