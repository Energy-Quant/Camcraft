//! Offline XYZAC checks from CamCraft's machine contract and synthetic table poses.
//! Gate map: covers camcraft_post::post::machine, camcraft_post::post::engine and examples/hnc848d-review.

use camcraft_post::machine::parse_mch;
use camcraft_post::post::{engine, machine};
use serde_json::{Value, json};

const PROFILE: &str = include_str!("../../../../examples/hnc848d-review/review.mch");
const POST: &str = include_str!("../../../../examples/hnc848d-review/hnc848d.cps");
const SAMPLE: &str = include_str!("../../../../examples/hnc848d-review/sample.cnc");

fn profile() -> Value {
    serde_json::from_str(PROFILE).unwrap()
}
fn mirror(m: &Value) -> Value {
    machine::mirror(&parse_mch(&m.to_string()).unwrap())
}
fn review(m: &Value, input: &str) -> Result<String, String> {
    engine::run(POST, &mirror(m), input)
        .map(|out| out.program)
        .map_err(|e| e.to_string())
}
fn refuses(m: &Value, input: &str, cause: &str) {
    let error = review(m, input).expect_err("unsafe input must not produce a listing");
    assert!(error.contains(cause), "{cause}: {error}");
}

#[test]
fn rtcp_declaration_is_distinct_from_tilt() {
    for state in [Some(true), Some(false), None] {
        let mut m = profile();
        m["controller"]["rtcp"] = json!(state);
        for input in [&m, &mirror(&m)] {
            let props = machine::script_props(input);
            assert_eq!(props["rtcp"], state != Some(false));
            assert_eq!(
                props.get("controllerRtcp").map(Value::as_bool),
                state.map(Some)
            );
        }
    }
    let mut raw = mirror(&profile());
    raw.as_object_mut().unwrap().remove("controller");
    assert_eq!(raw["rtcp"], true);
    assert!(machine::script_props(&raw).get("controllerRtcp").is_none());
}

#[test]
fn stroke_is_scaled_separately_from_program_travel() {
    let mut m = profile();
    m["kinematics"]["default"]["units"]["length"] = json!("inch");
    let x = &mut m["kinematics"]["default"]["parts"][0]["parts"][1]["parts"][0];
    assert_eq!(x["name"], "X");
    x["stroke"] = json!(2);
    x["parts"][0].as_object_mut().unwrap().remove("stroke");
    for input in [&m, &mirror(&m)] {
        let props = machine::script_props(input);
        assert_eq!(props["stroke"]["X"], 50.8);
        assert_eq!(props["stroke"]["Z"], Value::Null);
        assert_eq!(props["travel"]["X"][1], 450.0 * 25.4);
    }
}

#[test]
fn review_never_arms_rtcp_from_tilt_alone() {
    let mut m = profile();
    m["controller"].as_object_mut().unwrap().remove("rtcp");
    refuses(&m, SAMPLE, "controller.rtcp");
    m["controller"]["rtcp"] = json!(false);
    refuses(&m, SAMPLE, "controller.rtcp");
}

#[test]
fn review_holds_the_last_joint_pose_until_explicit_zero() {
    let input = SAMPLE.replace(" A -12000 B 0 C 16000", "").replace(
        "ENDSECTION",
        "Feed X 1000 Y 0 Z 63000 A 0 B 0 C 0 F 120000\nENDSECTION",
    );
    let out = review(&profile(), &input).unwrap();
    assert!(out.contains("G01 X1 Y0 Z62 A-12 C15 F120"), "{out}");
    assert!(out.contains("G01 X1 Y0 Z63 A0 C0 F120"), "{out}");
}

#[test]
fn review_checks_c_on_the_first_and_later_poses() {
    let mut m = profile();
    let c = &mut m["kinematics"]["default"]["parts"][0]["parts"][0]["parts"][0];
    assert_eq!(c["name"], "C");
    c["rollover"] = json!(false);
    c["travel"] = json!({"min":-15,"max":15});
    let edge = SAMPLE.replace("C 16000", "C -15000");
    assert!(review(&m, &edge).is_ok());
    refuses(&m, SAMPLE, "C travel");
    refuses(&m, &edge.replace("C 15000", "C 15001"), "C travel");
    m["kinematics"]["default"]["parts"][0]["parts"][0]["parts"][0]
        .as_object_mut()
        .unwrap()
        .remove("travel");
    refuses(&m, SAMPLE, "C travel");
}

#[test]
fn review_measures_the_tilted_slide_span_about_the_actual_pivot() {
    // Y span = 2*(Z-80)*sin(60 deg). XYZ stays fixed. A zero pivot would reject BOTH.
    let input = SAMPLE
        .replace("Z 65000 A -12000", "Z 340000 A -60000")
        .replace("X 1000 Y 0 Z 62000 A -12000", "X 0 Y 0 Z 340000 A 60000");
    refuses(&profile(), &input, "Y RTCP span");
    let clear = input.replace("340000", "330000");
    assert!(review(&profile(), &clear).is_ok());
    let mut shorter = profile();
    shorter["kinematics"]["default"]["parts"][0]["parts"][1]["stroke"] = json!(430);
    refuses(&shorter, &clear, "Y RTCP span");
}

#[test]
fn review_rotates_c_before_tilting_a() {
    let input = SAMPLE
        .replace(
            "X 0 Y 0 Z 65000 A -12000 B 0 C 15000",
            "X 250000 Y 0 Z 80000 A 90000 B 0 C -80000",
        )
        .replace(
            "X 1000 Y 0 Z 62000 A -12000 B 0 C 16000",
            "X 250000 Y 0 Z 80000 A 90000 B 0 C 80000",
        );
    refuses(&profile(), &input, "Z RTCP span");
}

#[test]
fn review_preserves_tip_words_and_only_emits_comments() {
    let out = review(&profile(), SAMPLE).unwrap();
    assert!(out.starts_with(";@ OFFLINE REVIEW ONLY"));
    assert!(out.lines().all(|s| s.starts_with(";@ ")));
    assert!(out.contains(";@ G01 X1 Y0 Z62 A-12 C16 F120"));
    assert!(out.trim_end().ends_with(";@ M30"));
    assert_eq!(out, review(&profile(), SAMPLE).unwrap());
}

#[test]
fn review_requires_a_physical_stroke_and_rejects_unknown_geometry() {
    let mut m = profile();
    m["kinematics"]["default"]["parts"][0]["parts"][1]
        .as_object_mut()
        .unwrap()
        .remove("stroke");
    refuses(&m, SAMPLE, "Y stroke");
    let mut m = profile();
    m["kinematics"]["default"]["parts"][0]["parts"][0]["pivot"] = json!([0, 0, 0]);
    refuses(&m, SAMPLE, "IRONMAC");
}

#[test]
fn review_does_not_reset_the_work_offset_span_between_sections() {
    let first = SAMPLE
        .replace("X 0 Y", "X -230000 Y")
        .replace("X 1000 Y", "X -229000 Y");
    let next = SAMPLE
        .split_once('\n')
        .unwrap()
        .1
        .replace("X 0 Y", "X 230000 Y")
        .replace("X 1000 Y", "X 229000 Y");
    assert!(review(&profile(), &first).is_ok());
    refuses(&profile(), &(first + &next), "X program span");
}

#[test]
fn review_refuses_changes_of_tool_or_diameter() {
    let next = SAMPLE.split_once('\n').unwrap().1;
    for second in [
        next.replace("TOOL 1", "TOOL 2"),
        next.replace("ToolDiameter 6", "ToolDiameter 8"),
    ] {
        refuses(
            &profile(),
            &format!("{SAMPLE}{second}"),
            "one tool per review",
        );
    }
}

#[test]
fn rollover_does_not_erase_explicit_travel_or_winding() {
    let mut m = profile();
    let wound = SAMPLE
        .replace("C 15000", "C 359000")
        .replace("C 16000", "C 361000");
    assert!(review(&m, &wound).unwrap().contains("C361 F120"));
    refuses(
        &m,
        &wound.replace("C 361000", "C 1000"),
        "ambiguous rotary unwind",
    );
    m["kinematics"]["default"]["parts"][0]["parts"][0]["parts"][0]["travel"] =
        json!({"min":-360,"max":360});
    refuses(&m, &wound, "C travel");
}

#[test]
fn review_catches_a_peak_between_records_and_off_midpoint() {
    let bad = include_str!("../../../../examples/hnc848d-review/sweep.cnc");
    let good = bad.replace("225000", "220000");
    assert!(review(&profile(), &good).is_ok());
    refuses(&profile(), bad, "Y RTCP span");
    refuses(&profile(), bad, "exceeds stroke 440 mm between moves 2 and 3");
}
