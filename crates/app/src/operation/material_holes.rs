//! Detect holes: the hole, boss and radial-hole lists of a source, read
//! from the same world-transformed facets generation machines (`material_of`),
//! split out of `material` along the domain seam (400-line law).
//!
//! Provenance: our own domain model - specced from public documentation of
//! commercial CAM workflows; no vendor source was consulted.

use super::*;

/// The hole list of one source, for the panel's Detect holes button:
/// the SAME world-transformed facets generation machines, so what is
/// detected is what will be drilled - a local-frame list would drift
/// from a moved part. A pure read; the caller (the UI, through a
/// command) decides what to do with the list.
pub fn holes_of(
    world: &World,
    setup: Option<&str>,
    src: &SrcRef,
) -> Result<Vec<crate::drilling::Hole>, GenError> {
    let m = material_of(world, setup, src)?;
    Ok(crate::drilling::recognize(&m.facets))
}

/// The boss list of one source (#985): the same world-transformed
/// facets, read for upright convex cylinders - what an external Thread
/// operation mills its thread on.
pub fn bosses_of(world: &World, setup: Option<&str>, src: &SrcRef) -> Result<Vec<crate::drilling::Hole>, GenError> {
    let m = material_of(world, setup, src)?;
    Ok(crate::drilling::recognize_bosses(&m.facets))
}

/// The radial hole list of one source, for Detect holes on a document
/// that holds a turret (M5.2 F2): the same world-transformed facets,
/// read a second way - closed cylindrical walls whose AXIS runs at
/// the spindle, found by the same weld law the Z pass runs.
pub fn cross_holes_of(
    world: &World,
    setup: Option<&str>,
    src: &SrcRef,
) -> Result<Vec<crate::drilling::CrossHole>, GenError> {
    let m = material_of(world, setup, src)?;
    Ok(crate::drilling::recognize_cross(&m.facets))
}

/// Detect holes (M2.4 C; shared with the MCP server by #312): `params`
/// with its source's holes, read NOW, written into whichever hole list
/// the kind has - the drill, the boring ride and the thread mill store
/// the same `holes` shape - plus the drill's radial list when the
/// mesh has directed holes and the machine has a turret. On a mill
/// (#3448) no radial hole is stored: each one is named in
/// [`DetectedHoles::skipped`]. `name` words the refusals. The caller
/// commits the result as one undoable `EditOperationParams`, so the
/// app's Detect holes button and the MCP `detect_holes` tool store the
/// same list. A Bore op keeps only the holes its tool's one ring clears
/// (#1556); each one left out is named in [`DetectedHoles::skipped`].
pub fn detect_holes(
    world: &World,
    name: &str,
    params: &OpParams,
    setup: Option<&str>,
    src: &SrcRef,
) -> Result<DetectedHoles, String> {
    let mut params = params.clone();
    // #985: an external Thread operation lists bosses, read the same way.
    if let OpParams::Thread { external: true, holes, .. } = &mut params {
        let found = bosses_of(world, setup, src).map_err(|e| e.to_string())?;
        if found.is_empty() {
            let (place, hint) = (super::detect_source::searched(src), super::detect_source::stock_hint(world, name, src));
            return Err(format!("no upright round bosses found in {place} - an external thread is milled on one{hint}"));
        }
        *holes = found;
        return Ok(DetectedHoles { params, skipped: Vec::new(), undersize: Vec::new() });
    }
    let is_drill = matches!(params, OpParams::Drill { .. });
    let holes: &mut Vec<_> = match &mut params {
        OpParams::Drill { holes, .. } | OpParams::Bore { holes, .. } | OpParams::Thread { holes, .. } => holes,
        _ => return Err(format!("'{name}' is not a drilling operation")),
    };
    let axial = holes_of(world, setup, src).map_err(|e| e.to_string())?;
    // #2601: directed mouths are read on every machine. #3448: a mill
    // has no turret, so each one is named in `skipped`, never stored.
    let radial = if !is_drill {
        Vec::new()
    } else {
        cross_holes_of(world, setup, src).map_err(|e| e.to_string())?
    };
    let (radial, side) = super::cross_reach::keep_reachable(world, setup, radial);
    if axial.is_empty() && radial.is_empty() {
        return Err(if !side.is_empty() {
            format!("no hole this Drill op can make along Z: {}", side.join("; "))
        } else {
            let (place, hint) = (super::detect_source::searched(src), super::detect_source::stock_hint(world, name, src));
            let what = if is_drill { "drilled holes" } else { "Z-axis holes" };
            let note = if is_drill { "Z or radial" } else { "this ride reads only those" };
            format!("no {what} found in {place} - {note}{hint}")
        });
    }
    *holes = axial;
    // #1556: a Bore op's ride is one ring; a hole wider than that ring
    // clears would leave a core - left out here, named, never stored.
    let mut skipped = super::bore_reach::skip_unborable(world, name, &mut params)?;
    skipped.extend(side);
    if let OpParams::Drill { cross, .. } = &mut params {
        *cross = radial;
    }
    // #2496: a hole wider than the drill stays (a pilot), named by size.
    let undersize = super::drill_size::detect_notes(world, name, &params);
    Ok(DetectedHoles { params, skipped, undersize })
}
