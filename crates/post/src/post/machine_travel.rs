//! The linear axes' stated travel (#1882) as the script's
//! `machine.travel`: `{ X: [min, max] | null, Y: ..., Z: ... }` in mm,
//! beside the rotary travel that `machine.rotaries[i].travel` carries,
//! and `machine.stroke`: `{ X: length | null, ... }`, the physical
//! slide length of each axis in mm - not the width of the program
//! band, which a work offset can shift anywhere along the slide.
//!
//! Provenance: our own script contract (`assets/posts/AGENTS.md`). The
//! numbers are the machine file's stated strokes, never a guess: an
//! axis that states none is `null`.

use crate::machine::parse_mch;
use serde_json::{json, Map, Value};

const LETTERS: [&str; 3] = ["X", "Y", "Z"];

fn pair(v: Option<&Value>) -> Value {
    let Some(a) = v.and_then(Value::as_array) else { return Value::Null };
    match (a.first().and_then(Value::as_f64), a.get(1).and_then(Value::as_f64)) {
        (Some(lo), Some(hi)) if lo.is_finite() && hi.is_finite() && lo <= hi => json!([lo, hi]),
        _ => Value::Null,
    }
}

/// Read the program bands and physical slide lengths together, in mm.
/// A raw tree needs the same unit conversion as the app's static mirror.
#[must_use]
pub fn linear(m: &Value) -> (Value, Value) {
    let mut travel = Map::new();
    for l in LETTERS {
        travel.insert(l.to_owned(), Value::Null);
    }
    let mut stroke = travel.clone();
    if let Some(axes) = m.pointer("/kinematics/static/axes").and_then(Value::as_array) {
        for a in axes {
            if let Some(l) = a.get("letter").and_then(Value::as_str).filter(|l| LETTERS.contains(l)) {
                travel.insert(l.to_owned(), pair(a.get("travel")));
                let length = a.get("stroke").and_then(Value::as_f64).filter(|s| s.is_finite() && *s > 0.0);
                stroke.insert(l.to_owned(), json!(length));
            }
        }
    } else if m.pointer("/kinematics/default/parts").is_some()
        && let Ok(parsed) = parse_mch(&m.to_string())
    {
        for a in parsed.axes.iter().filter(|a| !a.rotary && LETTERS.contains(&a.name.as_str())) {
            if let Some((lo, hi)) = a.travel {
                travel.insert(a.name.clone(), pair(Some(&json!([lo, hi]))));
            }
            stroke.insert(a.name.clone(), json!(a.stroke));
        }
    }
    (Value::Object(travel), Value::Object(stroke))
}
