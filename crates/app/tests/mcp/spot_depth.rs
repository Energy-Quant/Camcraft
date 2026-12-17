//! #7189: a Drill operation with `cycle: "spot"` and the same holes with
//! `cycle: "drill"`, posted side by side. The spot cycle's own depth law
//! (2 mm under the mouth, or a shallower floor) is kept only where the op
//! states no depth: a stated `bottom_z` posts that depth, and a spot that
//! stops above the hole floor says so in a note on generate.
//!
//! Provenance: clean-room fixture (the #5613 four-hole block) over RS-274 /
//! ISO 6983 `G81` and general spot-drilling practice; no vendor material.

use super::drill_r_plane::write_four_hole_block_stl;
use super::{tmp_dir, Client};
use serde_json::{json, Value};

/// The block's top face is Z 20 (program Z0 under the corner G54); its
/// holes stand at (+-30, +-15).
fn holes(floor_z: f64) -> Value {
    let at = [[-30.0, -15.0], [30.0, -15.0], [30.0, 15.0], [-30.0, 15.0]];
    let hs: Vec<Value> = at
        .iter()
        .map(|xy| json!({ "xy": xy, "radius": 2.5, "entry_z": 20.0, "floor_z": floor_z, "through": false, "stepped": false }))
        .collect();
    Value::Array(hs)
}

/// The one op's G81 Z word and its generate notes, for these params.
fn post_one(tag: &str, params: Value) -> (String, Vec<String>) {
    let dir = tmp_dir(&format!("spot-depth-{tag}"));
    let stl = dir.join("block.stl");
    write_four_hole_block_stl(&stl);
    let mut c = Client::new();
    c.request("initialize", json!({ "protocolVersion": "2025-06-18" }));
    c.ok("import_model", json!({ "path": stl.display().to_string() }));
    c.ok("set_stock", json!({ "box": { "dx": 100.0, "dy": 60.0, "dz": 20.0 } }));
    c.ok("set_wcs", json!({ "origin": [-50.0, -30.0, 20.0] }));
    c.ok("add_tool", json!({ "catalog": "DR-0500" }));
    c.ok("add_operation", json!({ "kind": "drill", "tool": "DR-0500", "source": "block", "name": "D", "params": params }));
    let generated = c.ok("generate", json!({}));
    let notes: Vec<String> = generated["generated"]
        .as_array()
        .and_then(|ops| ops.iter().find(|o| o["name"] == "D"))
        .and_then(|o| o["notes"].as_array())
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let v = c.ok("verify", json!({}));
    assert_eq!(v["ok"], json!(true), "{tag}: {v}");
    let nc = dir.join("out.nc");
    c.ok("post", json!({ "output": nc.display().to_string(), "post": "Haas" }));
    let program = std::fs::read_to_string(&nc).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let z = program
        .lines()
        .find(|l| l.split_whitespace().any(|w| w == "G81"))
        .and_then(|l| l.split_whitespace().find(|w| w.starts_with('Z')).map(str::to_owned))
        .unwrap_or_else(|| panic!("{tag}: no G81 Z word in:\n{program}"));
    (z, notes)
}

fn spot_note(notes: &[String]) -> Option<&String> {
    notes.iter().find(|n| n.starts_with("Spot depth:"))
}

/// The R plane 2 mm over the top face, as in the issue.
fn params(cycle: &str, floor_z: f64, bottom_z: Option<f64>) -> Value {
    let mut p = json!({ "cycle": cycle, "holes": holes(floor_z), "top_z": { "reference": "fixed", "offset": 22.0 } });
    if let Some(b) = bottom_z {
        p["bottom_z"] = json!({ "reference": "fixed", "offset": b });
    }
    p
}

#[test]
fn spot_and_drill_on_the_same_holes_post_their_depths_and_the_spot_law_is_a_note() {
    // The issue's holes: 2.75 mm deep (floor Z 17.25 under a mouth at 20).
    let (drill, notes) = post_one("drill", params("drill", 17.25, None));
    assert_eq!(drill, "Z-2.75", "the drill cycle cuts to the hole floor");
    assert!(spot_note(&notes).is_none(), "a drill cycle has no spot note: {notes:?}");

    // No stated depth: the spot law dimples 2 mm under the mouth - and
    // says so, naming the depth used, the floor and how to state one.
    let (spot, notes) = post_one("spot", params("spot", 17.25, None));
    assert_eq!(spot, "Z-2.", "the spot law: 2 mm under the mouth");
    let n = spot_note(&notes).unwrap_or_else(|| panic!("the replaced depth is reported: {notes:?}"));
    for w in ["2.000 mm below each hole mouth", "4 holes", "Z 18.000 mm", "floor is Z 17.250 mm", "bottom_z"] {
        assert!(n.contains(w), "'{w}' in: {n}");
    }

    // A stated bottom_z is the spot depth, deeper or shallower than 2 mm.
    for (b, word) in [(17.25, "Z-2.75"), (18.5, "Z-1.5")] {
        let (spot, notes) = post_one("bottom", params("spot", 17.25, Some(b)));
        assert_eq!(spot, word, "spot with bottom_z {b}");
        assert!(spot_note(&notes).is_none(), "a stated depth was cut: {notes:?}");
    }

    // A floor shallower than 2 mm is the spot's bottom, with no note.
    let (spot, notes) = post_one("shallow", params("spot", 18.5, None));
    assert_eq!(spot, "Z-1.5", "a shallow floor bounds the spot");
    assert!(spot_note(&notes).is_none(), "the floor was reached: {notes:?}");
}

#[test]
fn list_operation_types_says_how_deep_a_spot_cuts() {
    let mut c = Client::new();
    let listed = c.ok("list_operation_types", json!({ "kind": "drill" }));
    let cycle = listed["kinds"][0]["fields"]
        .as_array()
        .and_then(|fs| fs.iter().find(|f| f["name"] == "cycle"))
        .cloned()
        .unwrap_or_default();
    let d = cycle["description"].as_str().unwrap_or_default();
    for w in ["\"spot\"", "2 mm below each hole mouth", "bottom_z is the spot depth", "Spot depth:"] {
        assert!(d.contains(w), "'{w}' in the cycle field: {cycle}");
    }
    assert!(cycle["values"].as_array().is_some_and(|v| v.contains(&json!("spot"))), "{cycle}");
}

#[test]
fn a_hole_pattern_spot_deeper_than_two_mm_cuts_its_stated_depth() {
    // add_hole_pattern's spot depth is stated: 3 mm under the stock top
    // Z 20 is the spot's bottom_z, never the 2 mm law.
    let mut c = Client::new();
    c.request("initialize", json!({ "protocolVersion": "2025-06-18" }));
    c.ok("set_stock", json!({ "box": { "dx": 100.0, "dy": 80.0, "dz": 20.0 } }));
    c.ok("set_wcs", json!({ "origin": [0.0, 0.0, 20.0] }));
    c.ok("add_tool", json!({ "catalog": "DR-0600" }));
    c.ok("add_tool", json!({ "catalog": "DR-0400" }));
    c.ok("add_hole_pattern", json!({
        "kind": "Drill", "tool": "DR-0600", "name": "P",
        "pattern": { "points": [[10.0, 10.0], [-10.0, 10.0]] },
        "diameter": 6.0, "depth": 10.0,
        "params": { "cycle": "drill" },
        "spot": { "tool": "DR-0400", "depth": 3.0 }
    }));
    let ops = c.ok("get_job", json!({}))["operations"].as_array().cloned().unwrap_or_default();
    let spot = ops.iter().find(|o| o["name"] == "P spot").cloned().unwrap_or_default();
    assert_eq!(spot["params"]["drill"]["bottom_z"], json!({ "reference": "fixed", "offset": 17.0 }), "{spot}");
    let generated = c.ok("generate", json!({}));
    let notes = generated["generated"].as_array().and_then(|o| o.iter().find(|o| o["name"] == "P spot")).cloned().unwrap_or_default();
    let notes = notes["notes"].as_array().cloned().unwrap_or_default();
    assert!(notes.iter().filter_map(Value::as_str).all(|n| !n.starts_with("Spot depth:")), "{notes:?}");
    let dir = tmp_dir("spot-depth-pattern");
    let nc = dir.join("out.nc");
    c.ok("post", json!({ "output": nc.display().to_string(), "post": "Haas" }));
    let program = std::fs::read_to_string(&nc).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let first = program.lines().find(|l| l.split_whitespace().any(|w| w == "G81")).unwrap_or_default();
    assert!(first.split_whitespace().any(|w| w == "Z-3."), "the spot posts its 3 mm under the G54 top: {first}\n{program}");
}
