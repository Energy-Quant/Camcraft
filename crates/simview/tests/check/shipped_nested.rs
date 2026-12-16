//! #4124: the machine-part collision check judges the shipped machine
//! files that now nest their `head` under the Z slide. Before the change
//! these files stated the head beside the axes, the generated model had no
//! steel body on either side, and `camcraft-sim check` said NOT JUDGED for
//! the machine model. Now the model is judged: a program at a working
//! offset passes, and the same program with the spindle nose driven under
//! the table fails on the Z slide body, as `vmc.mch` did before the change.
//!
//! Gate map: covers camcraft-simview src/check.
//!
//! Provenance: the shipped machine files; our own program and assertions.

use super::{at, check, program, text, tmp, STOCK, TOOLS};

/// The re-nested files whose verdict changed, with the part that the Z
/// slide body meets when the nose is under the table: the X slide of a
/// table mill, the base of a gantry router.
const NESTED: &[(&str, &str)] = &[
    ("haas-vf2.mch", "sld"),
    ("tormach-1100mx.mch", "sld"),
    ("carbide3d-shapeoko-5-pro-4x4.mch", "base"),
    ("sienci-altmill-4x8.mch", "base"),
    ("tormach-xstech.mch", "base"),
];

fn run(mch: &str, z: &str) -> (Option<i32>, String) {
    let nc = tmp(&format!("nested-{mch}-{z}.nc"), &program(""));
    let (post, mch) = (at("assets/posts/fanuc.cps"), at(&format!("assets/machines/{mch}")));
    let wcs = format!("G54=0,0,{z}");
    let o = check(&[
        &nc, "--post", &post, "--machine", &mch, "--stock", STOCK, "--tools", TOOLS, "--wcs", &wcs, "--start", "0,0,50",
    ]);
    (o.status.code(), text(&o))
}

#[test]
fn the_nested_shipped_machines_are_judged_and_clear_at_a_working_offset() {
    for (mch, _) in NESTED {
        // G54 at machine Z200: the slot at work Z-2 runs at machine Z198,
        // above the table top at machine Z0.
        let (code, out) = run(mch, "200");
        assert!(!out.contains("NOT JUDGED  machine model"), "{mch}:\n{out}");
        assert!(
            out.contains("PASS        machine model: 5 moves: the spindle side clears the work side (judged on a generated model)"),
            "{mch}:\n{out}"
        );
        assert_eq!(code, Some(0), "{mch}: each check runs and passes:\n{out}");
    }
}

#[test]
fn the_nested_shipped_machines_fail_with_the_nose_under_the_table() {
    for (mch, hit) in NESTED {
        // G54 at machine Z-150: the start (work Z50) is at machine Z-100,
        // under the table top at machine Z0; line 9 (G0 Z2.) starts at
        // machine Z-140 over X-30 and lowers the nose further.
        let (code, out) = run(mch, "-150");
        assert_eq!(code, Some(2), "{mch}:\n{out}");
        let first = format!("FAIL        machine model: line 8: the slide body of part col meets part {hit} at machine X0.000 Y0.000 Z-100.000");
        assert!(out.contains(&first), "{mch}: want {first}\n{out}");
        let want = format!(
            "FAIL        machine model: line 9: the slide body of part col meets part {hit} at machine X-30.000 Y0.000 Z-140.000 (judged on a generated model)"
        );
        assert!(out.contains(&want), "{mch}: want {want}\n{out}");
    }
}
