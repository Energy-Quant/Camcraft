//! The per-pick routing of the selection walk: each picked face, chain
//! or patch goes to the closed loops, to the open runs a Contour-like
//! kind rides, or to the run-out strips a Face clears to - or is refused
//! by name. Split out of `selection.rs` (#2494, the 400-line law); the
//! routing itself is unchanged. Provenance: our own selection law; no
//! vendor material consulted.

use super::*;

/// What the routing reads: the kind's flags and what the walk computed
/// once before it (the stitched runs, the silhouettes, the frames).
pub(super) struct Route<'a> {
    pub(super) facing: bool,
    pub(super) pocket: bool,
    pub(super) band: bool,
    pub(super) contour: bool,
    pub(super) stitched: &'a HashMap<usize, usize>,
    pub(super) envelope: Option<&'a Region>,
    pub(super) material_sil: Option<&'a Region>,
    pub(super) opframe: &'a OpFrame,
    /// #6594 S3a: the exact points of the picked chains, if any.
    pub(super) exact: &'a super::exact_loop::ExactChains,
    pub(super) frame: Option<&'a crate::cl::TiltedFrame>,
}

/// Where the routed picks land.
pub(super) struct Sink<'s> {
    pub(super) loops: &'s mut Vec<Loop>,
    pub(super) rims: &'s mut Vec<Vec<(i64, i64)>>,
    pub(super) chains: &'s mut Vec<Vec<Point2>>,
    pub(super) strips: &'s mut Vec<Loop>,
}

/// Route every pick of `items` into `sink`, in pick order.
pub(super) fn route_picks(
    world: &World,
    setup: Option<&str>,
    items: &[GeoSel],
    params: &OpParams,
    route: &Route,
    sink: &mut Sink,
) -> Result<(), GenError> {
    for (gi, g) in items.iter().enumerate() {
        let Some(entity) = model::find_by_name(world, &g.entity) else {
            return Err(GenError::Invalid(format!(
                "the selection names '{}', which is gone",
                g.entity
            )));
        };
        let Some(features) = model::features_of(world, &entity) else {
            return Err(GenError::Invalid(format!(
                "'{}' has no geometry to select from",
                g.entity
            )));
        };
        let loc = route.opframe.pose_in_setup(world, &entity).unwrap_or_default();
        let label = crate::pick::geo_label(world, g);
        match g.feature {
            FeatureSel::Vertex(_) => {
                // A point bounds no region: refuse by name, never drop it.
                return Err(GenError::Invalid(format!(
                    "{label} is a point - a boundary needs faces or edge chains; pick those, or use the vertex as a height or origin reference"
                )));
            }
            FeatureSel::SketchChain(_) | FeatureSel::SketchLayer(_) => {
                return Err(GenError::Invalid(format!(
                    "{label} is a DXF sketch feature - only 2D Contour machines sketch picks"
                )));
            }
            FeatureSel::Face(fid) => {
                let Some(f) = features.faces.iter().find(|f| f.id == fid) else {
                    return Err(GenError::Invalid(format!(
                        "{label} is no longer in the model: re-pick it"
                    )));
                };
                let n = transform_point(
                    Point3::new(f.normal[0], f.normal[1], f.normal[2]),
                    Point3::ZERO,
                    loc.rot,
                );
                if route.facing && n.z.abs() < FACE_TILT_MAX_DEG.to_radians().cos() {
                    // #1510: a face level only in a tilted WCS says why.
                    if let Some(why) = crate::setup_wcs_tilt::setup_problem(world, setup) {
                        return Err(GenError::Invalid(format!("{label} is not horizontal - a facing pass needs a floor on the machine, and {why}")));
                    }
                    return Err(GenError::Invalid(format!(
                        "{label} is not horizontal - a facing pass needs a floor; machine its boundary with a 2D Contour instead"
                    )));
                }
                if f.loops.iter().all(|l| matches!(l.kind, LoopKind::Open)) {
                    return Err(GenError::Invalid(format!(
                        "{label} is an open sheet; select its edge chain instead"
                    )));
                }
                for l in &f.loops {
                    if matches!(l.kind, LoopKind::Open) {
                        continue;
                    }
                    let pts: Vec<Point2> = l
                        .verts
                        .iter()
                        .filter_map(|&vi| features.verts.get(vi as usize))
                        .map(|p| {
                            plane_xy(transform_point(Point3::new(p[0], p[1], p[2]), loc.pos, loc.rot), route.frame)
                        })
                        .collect();
                    push_loop(&label, pts, sink.loops, sink.rims)?;
                }
            }
            FeatureSel::Chain(cid) => {
                let Some(c) = crate::model::resolve_chain(&features, cid) else {
                    return Err(GenError::Invalid(format!(
                        "{label} is no longer in the model: re-pick it"
                    )));
                };
                let xy: Vec<Point2> = route
                    .exact
                    .points(&g.entity, &features, &c)
                    .iter()
                    .map(|p| plane_xy(transform_point(Point3::new(p[0], p[1], p[2]), loc.pos, loc.rot), route.frame))
                    .collect();
                if !c.closed {
                    if route.stitched.contains_key(&gi) {
                        // The stitch pass closed this run's ends into a
                        // ring with its siblings; the ring is already
                        // in `loops`, routed like any closed chain.
                        continue;
                    }
                    if route.pocket {
                        if route.band {
                            continue;
                        }
                        return Err(open_band::mid_edge(&label, params));
                    }
                    if route.contour {
                        // The run's consumer: a centerline pass along
                        // these exact points, XY like everything else
                        // here - the Z ladder is the operation's.
                        sink.chains.push(xy);
                    } else if route.facing {
                        // M1.5.1 issue C: the run is the limit - face
                        // from it out to the stock edge. No stock and
                        // no source footprint means nowhere to run to,
                        // said by name rather than dropped.
                        let Some(env) = route.envelope else {
                            return Err(GenError::Invalid(format!(
                                "{label} is an open run and nothing bounds the plane around it - set up stock or close the pick into a chain"
                            )));
                        };
                        sink.strips.push(extend_run_to_footprint(
                            &label,
                            &xy,
                            env,
                            route.material_sil,
                        )?);
                    } else {
                        // Trace used to drop the run in silence; the
                        // Prime Directive's answer is a named refusal -
                        // and the name is the kind the user picked:
                        // Engrave is the trace's twin (M2.4 B), and a
                        // trace row's truth is this row's truth.
                        return Err(GenError::Invalid(format!(
                            "{label} is an open run - {} machines a closed boundary; use a 2D Contour or close the pick into a chain",
                            params.kind().info().label
                        )));
                    }
                    continue;
                }
                push_loop(&label, xy, sink.loops, sink.rims)?;
            }
            FeatureSel::Patch(pid) => {
                let Some(rings) = feature::patch_rings(&features, pid) else {
                    return Err(GenError::Invalid(format!(
                        "{label} is no longer in the model: re-pick it"
                    )));
                };
                // The Face arm's horizontal-tilt rule deliberately does not
                // apply: a patch is exactly how one asks for a wall. The
                // wall's rims go through the same seams as any closed
                // boundary - `push_loop`'s canonical-rim dedupe drops the
                // bottom rim of a vertical wall as the XY twin of the top,
                // so the region is the footprint the weld encloses, never
                // an even-odd sliver of its own skin - and the facing
                // material-side rule below turns a bore wall's rim around
                // the air it rings into the annulus the cut needs.
                let mut drew = false;
                for r in rings.iter().filter(|r| r.closed) {
                    let pts: Vec<Point2> = r
                        .verts
                        .iter()
                        .filter_map(|&vi| features.verts.get(vi as usize))
                        .map(|p| {
                            plane_xy(transform_point(Point3::new(p[0], p[1], p[2]), loc.pos, loc.rot), route.frame)
                        })
                        .collect();
                    push_patch_ring(&label, (&features, pid), pts, sink.loops, sink.rims)?;
                    drew = true;
                }
                if !drew {
                    return Err(GenError::Invalid(format!(
                        "{label} bounds no closed ring - re-pick it"
                    )));
                }
            }
        }
    }
    Ok(())
}
