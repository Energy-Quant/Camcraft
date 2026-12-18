//! #7470: Rotary Flow's radial stepdown at the document's own laws - the
//! seed (unset), the store door, and the staleness digest (a stepdown or
//! a cap edit regenerates).
//! Provenance: our own tests.

use super::seed::seed_params;
use super::{OpParams, OpType};

fn with(stepdown: Option<f64>, max: Option<u32>) -> OpParams {
    let mut p = seed_params(OpType::RotaryFlow.ordinal());
    let OpParams::RotaryFlow { stepdown: s, max_passes: m, .. } = &mut p else { unreachable!("Rotary Flow") };
    (*s, *m) = (stepdown, max);
    p
}

#[test]
fn rotary_flow_seeds_no_stepdown_and_its_door_takes_only_a_depth() {
    let OpParams::RotaryFlow { stepdown, max_passes, .. } = seed_params(OpType::RotaryFlow.ordinal()) else {
        unreachable!("Rotary Flow")
    };
    assert_eq!((stepdown, max_passes), (None, None));
    assert!(with(Some(0.5), Some(1)).is_sane());
    for bad in [with(Some(0.0), None), with(Some(-1.0), None), with(Some(f64::NAN), None), with(Some(1.0), Some(0)), with(None, Some(3))] {
        assert!(!bad.is_sane(), "{bad:?}");
    }
}

#[test]
fn a_stepdown_or_cap_edit_regenerates() {
    use std::hash::Hasher;
    let world = crate::world::new_world();
    let digest = |p: &OpParams| {
        let mut h = std::hash::DefaultHasher::new();
        p.stamp_with(&world, None, None, &mut h);
        h.finish()
    };
    let all = [with(None, None), with(Some(1.0), None), with(Some(1.5), None), with(Some(1.0), Some(3)), with(Some(1.0), Some(4))];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(digest(a), digest(b), "{a:?} / {b:?}");
        }
    }
}
