//! #5890: a plain click on a flat top beside fillets takes that face
//! alone; the second click of a double-click takes the tangent faces and
//! folds into the first click's undo step, so one Undo returns to the state
//! before the pair. A face and a band never overlap in the list. Run through
//! the viewport's own feature-click route (`feature_click::click`).
//! Provenance: our own pick law test over our own shell; no vendor material.

use camcraft_app::commands::ImportModel;
use camcraft_app::geometry::{Mesh, Point3, Triangle};
use camcraft_app::operation::{self, FeatureSel, GeoSel, OpType};

use super::*;
use crate::interact::Mods;

const X0: f64 = 200.0;
const TOP: f64 = 10.0;

/// A 40 x 40 x 10 plate at x = X0, its two long top edges rounded r 3 in 6
/// chords each.
fn plate() -> Mesh {
    let step = std::f64::consts::FRAC_PI_2 / 6.0;
    let mut p = vec![[0.0, 0.0], [40.0, 0.0]];
    for k in 0..=6 {
        let a = f64::from(k) * step;
        p.push([37.0 + 3.0 * a.cos(), 7.0 + 3.0 * a.sin()]);
    }
    for k in (0..=6).rev() {
        let a = f64::from(k) * step;
        p.push([3.0 - 3.0 * a.cos(), 7.0 + 3.0 * a.sin()]);
    }
    let n = p.len();
    let v = |i: usize, y: f64| Point3::new(X0 + p[i % n][0], y, p[i % n][1]);
    let mut t = Vec::new();
    for i in 0..n {
        t.push(Triangle::new(v(i, 0.0), v(i, 40.0), v(i + 1, 40.0)));
        t.push(Triangle::new(v(i, 0.0), v(i + 1, 40.0), v(i + 1, 0.0)));
    }
    for k in 1..n - 1 {
        t.push(Triangle::new(v(0, 0.0), v(k, 0.0), v(k + 1, 0.0)));
        t.push(Triangle::new(v(0, 40.0), v(k + 1, 40.0), v(k, 40.0)));
    }
    Mesh::from_facets(t)
}

fn px_of(sh: &ShellUi, q: [f64; 3]) -> [f32; 2] {
    let ([x0, y0], [x1, y1]) = sh.state.viewport_rect;
    let (w, hgt) = (x1 - x0, y1 - y0);
    let uv = interact::project_uv(&sh.state.cam.mvp(f64::from(w / hgt)), q).expect("on screen");
    [x0 + uv[0] * w, y0 + uv[1] * hgt]
}

/// The plate beside the seed block, a Face operation open in Faces mode, the
/// Top view in orthographic framing it.
fn harness() -> (Harness<'static, ShellUi>, String) {
    let mut h = shell_harness();
    let name = "Op2".to_owned();
    {
        let st = &mut h.state_mut().state;
        st.history.execute(&st.world, ImportModel::from_mesh("plate", plate()));
        let seed = model::find_by_name(&st.world, "Contour1").and_then(|e| model::operation_of(&st.world, &e)).expect("seed op");
        st.pending.push_back(CommandKind::CreateOperation {
            name: name.clone(),
            tool: seed.tool.clone(),
            src: SrcRef::Stock,
            params: operation::retype_params(&seed.params, OpType::Face.ordinal()),
        });
        st.drain_actions();
        crate::actions::target(st, UiTarget::Operation(name.clone()));
    }
    h.run();
    let st = &mut h.state_mut().state;
    st.geo_pick = GeoPick::Face;
    let cam = crate::viewport::Camera::frame([X0 + 20.0, 20.0, 5.0], 60.0).toward([0.0, 0.0, 1.0]);
    st.cam = crate::viewport::Camera { projection: crate::viewport::ProjectionMode::Orthographic, ..cam };
    h.run();
    (h, name)
}

fn picks(h: &Harness<'static, ShellUi>, name: &str) -> Vec<GeoSel> {
    let st = &h.state().state;
    let op = model::find_by_name(&st.world, name).expect("op");
    match model::operation_of(&st.world, &op).map(|o| o.src) {
        Some(SrcRef::Selection(items)) => items,
        _ => Vec::new(),
    }
}

/// One viewport click at `q`, then the frames' worth of drained commands.
fn click(h: &mut Harness<'static, ShellUi>, q: [f64; 3], mods: Mods) {
    let p = px_of(h.state(), q);
    let st = &mut h.state_mut().state;
    crate::feature_click::click(st, p, mods);
    st.drain_actions();
}

fn top() -> [f64; 3] {
    [X0 + 20.0, 20.0, TOP]
}

fn fillet() -> [f64; 3] {
    [X0 + 39.0, 20.0, 8.5]
}

fn dbl() -> Mods {
    Mods { double: true, ..Default::default() }
}

fn ctrl() -> Mods {
    Mods { command: true, ..Default::default() }
}

fn undo(h: &mut Harness<'static, ShellUi>) {
    let st = &mut h.state_mut().state;
    st.pending.push_back(CommandKind::Undo);
    st.drain_actions();
}

#[test]
fn a_plain_click_on_the_flat_top_takes_that_face_alone() {
    let (mut h, name) = harness();
    click(&mut h, top(), Mods::default());
    let got = picks(&h, &name);
    assert!(matches!(got.as_slice(), [GeoSel { feature: FeatureSel::Face(_), .. }]), "one flat face: {got:?}");
}

#[test]
fn a_double_click_takes_the_tangent_faces_in_one_undo_step() {
    let (mut h, name) = harness();
    let before = picks(&h, &name);
    click(&mut h, top(), Mods::default());
    click(&mut h, top(), dbl());
    let got = picks(&h, &name);
    assert!(matches!(got.as_slice(), [GeoSel { feature: FeatureSel::Patch(_), .. }]), "the band, once: {got:?}");
    undo(&mut h);
    assert_eq!(picks(&h, &name), before, "one Undo returns to the state before the first click");
    let st = &mut h.state_mut().state;
    st.pending.push_back(CommandKind::Redo);
    st.drain_actions();
    assert!(matches!(picks(&h, &name).as_slice(), [GeoSel { feature: FeatureSel::Patch(_), .. }]), "and Redo brings the band back");
}

#[test]
fn a_plain_click_after_a_double_click_still_takes_one_face() {
    let (mut h, name) = harness();
    click(&mut h, top(), Mods::default());
    click(&mut h, top(), dbl());
    click(&mut h, fillet(), Mods::default());
    let got = picks(&h, &name);
    assert!(matches!(got.as_slice(), [GeoSel { feature: FeatureSel::Patch(_), .. }]), "one curved face replaced the band: {got:?}");
    let band = picks(&h, &name);
    click(&mut h, top(), Mods::default());
    assert_ne!(picks(&h, &name), band, "the top replaced it again");
}

#[test]
fn a_face_never_sits_beside_a_band_that_holds_it() {
    let (mut h, name) = harness();
    // Ctrl+click the fillet and the top, then Ctrl+double-click the top: the
    // band takes the top's face and the fillet's strips out of the list.
    click(&mut h, fillet(), Mods::default());
    click(&mut h, top(), ctrl());
    assert_eq!(picks(&h, &name).len(), 2, "a fillet and a flat: {:?}", picks(&h, &name));
    click(&mut h, top(), Mods { command: true, double: true, ..Default::default() });
    let got = picks(&h, &name);
    assert!(matches!(got.as_slice(), [GeoSel { feature: FeatureSel::Patch(_), .. }]), "only the band: {got:?}");
    // A face the listed band holds adds nothing, by name.
    click(&mut h, top(), ctrl());
    assert_eq!(picks(&h, &name), got, "unchanged");
    assert!(h.state().state.status.contains("already part of the picked tangent faces"), "{}", h.state().state.status);
}

#[test]
fn a_double_click_leaves_an_armed_pickers_status_alone() {
    let (mut h, name) = harness();
    let st = &mut h.state_mut().state;
    st.wire_sync.armed = true;
    *st.status = "sentinel".into();
    let p = px_of(h.state(), top());
    let st = &mut h.state_mut().state;
    crate::feature_click::click(st, p, dbl());
    assert_eq!(st.status, "sentinel", "the second click of a double-click does not rewrite the picker's line");
    assert!(picks(&h, &name).is_empty(), "and adds no geometry");
}

/// The open boundary row's draft picks (no history: Apply commits them).
fn open_boundary(h: &Harness<'static, ShellUi>) -> Vec<GeoSel> {
    h.state().state.op_ui.area.open.as_ref().map(|o| o.picks.clone()).unwrap_or_default()
}

#[test]
fn a_ctrl_double_click_in_a_boundary_row_keeps_no_face_beside_its_band() {
    let (mut h, _) = harness();
    h.state_mut().state.boundary_pick = Some(crate::state::BoundaryPick::Open);
    click(&mut h, fillet(), Mods::default());
    click(&mut h, top(), ctrl());
    assert_eq!(open_boundary(&h).len(), 2, "a fillet and a flat: {:?}", open_boundary(&h));
    click(&mut h, top(), Mods { command: true, double: true, ..Default::default() });
    let got = open_boundary(&h);
    assert!(matches!(got.as_slice(), [GeoSel { feature: FeatureSel::Patch(_), .. }]), "only the band: {got:?}");
    click(&mut h, top(), ctrl());
    assert_eq!(open_boundary(&h), got, "a face the band holds is refused, not added");
    assert!(h.state().state.status.contains("already part of the picked tangent faces"), "{}", h.state().state.status);
}

#[test]
fn a_double_click_in_the_do_not_touch_row_protects_the_band_once() {
    let (mut h, _) = harness();
    h.state_mut().state.boundary_pick = Some(crate::state::BoundaryPick::DoNotTouch);
    click(&mut h, top(), Mods::default());
    let one = h.state().state.op_ui.area.do_not_touch.picks.clone();
    assert!(matches!(one.as_slice(), [GeoSel { feature: FeatureSel::Face(_), .. }]), "a plain click protects one face: {one:?}");
    click(&mut h, top(), dbl());
    let two = h.state().state.op_ui.area.do_not_touch.picks.clone();
    assert!(matches!(two.as_slice(), [GeoSel { feature: FeatureSel::Patch(_), .. }]), "the band replaced the face: {two:?}");
}

/// A second Face operation beside the harness's `Op2`.
fn add_op(h: &mut Harness<'static, ShellUi>, name: &str) {
    let st = &mut h.state_mut().state;
    let seed = model::find_by_name(&st.world, "Contour1").and_then(|e| model::operation_of(&st.world, &e)).expect("seed op");
    st.pending.push_back(CommandKind::CreateOperation {
        name: name.to_owned(),
        tool: seed.tool.clone(),
        src: SrcRef::Stock,
        params: operation::retype_params(&seed.params, OpType::Face.ordinal()),
    });
    st.drain_actions();
}

fn open_op(h: &mut Harness<'static, ShellUi>, name: &str) {
    crate::actions::target(&mut h.state_mut().state, UiTarget::Operation(name.to_owned()));
    h.run();
}

/// mkinney's review probe: the first click of a double-click is refused
/// ("already selected"), so it makes no step - and the second click must not
/// undo the newest step of ANOTHER operation.
#[test]
fn a_double_click_whose_first_click_made_no_step_undoes_nothing_of_another_operation() {
    let (mut h, op2) = harness();
    add_op(&mut h, "Op3");
    open_op(&mut h, "Op3");
    click(&mut h, top(), Mods::default());
    assert!(matches!(picks(&h, "Op3").as_slice(), [GeoSel { feature: FeatureSel::Face(_), .. }]), "Op3 holds the top face");
    open_op(&mut h, &op2);
    click(&mut h, fillet(), Mods::default());
    let op2_before = picks(&h, &op2);
    assert_eq!(op2_before.len(), 1, "Op2 holds its fillet");
    open_op(&mut h, "Op3");
    click(&mut h, top(), Mods { command: true, ..Default::default() }); // already selected: no step
    click(&mut h, top(), Mods { command: true, double: true, ..Default::default() });
    let op3 = picks(&h, "Op3");
    assert!(matches!(op3.as_slice(), [GeoSel { feature: FeatureSel::Patch(_), .. }]), "Op3 holds the band: {op3:?}");
    assert_eq!(picks(&h, &op2), op2_before, "Op2's newest pick step was left alone");
}
