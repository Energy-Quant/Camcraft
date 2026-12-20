use super::*;
use camcraft_geometry::geo2d::{Point2, segment_gap};
use glam::Vec3;

#[test]
fn groups_plate_triangles_and_keeps_real_boundaries() {
    let demo = demo();
    let part = recognize(&demo.meshes).unwrap();
    assert_eq!(part.faces.len(), 10);
    assert_eq!(part.faces.iter().filter(|face| face.eligible).count(), 1);
    let face = &part.faces[0];
    assert_eq!(face.z, 12.0);
    assert_eq!(face.area, 100.0 * 70.0 - 32.0 * 20.0);
    assert_eq!(face.holes, 1);
    assert_eq!(part.highlight(0).len(), 24);
    let edges = part.outline(0);
    assert_eq!(edges.len(), 16);
    assert!(edges.contains(&[-16.0, -10.0, 12.0]));
}

#[test]
fn coincident_bodies_have_separate_faces_and_stable_ids() {
    let first = demo().meshes.remove(0);
    let mut second = demo().meshes.remove(0);
    let triangles = second.vertices.as_chunks_mut::<3>().0;
    triangles.reverse();
    let part = recognize(&[first, second]).unwrap();
    assert_eq!(part.faces.len(), 20);
    assert_eq!((part.faces[0].body, part.faces[1].body), (0, 1));
    assert_eq!(part.faces[0].id, part.faces[1].id);
    assert!(part.faces[0].eligible && part.faces[1].eligible);
}

#[test]
fn passes_clear_the_cutout_and_outside_for_the_entire_segment() {
    let part = recognize(&demo().meshes).unwrap();
    let path = part.passes(0, 8.0, 3.0).unwrap();
    assert!(!path.segments.is_empty());
    let mut rows = Vec::new();
    let mut length = 0.0;
    let xy = |[x, y, _]: [f32; 3]| Point2::new(f64::from(x), f64::from(y));
    let edges = part.outline(0);
    for &[a, b] in &path.segments {
        assert_eq!(a[2], 12.0);
        assert_eq!(a[1], b[1]);
        assert!(a[0] < b[0]);
        for &[p, q] in edges.as_chunks::<2>().0 {
            assert!(segment_gap(xy(a), xy(b), xy(p), xy(q)) >= 4.0);
        }
        rows.push(a[1]);
        length += f64::from(b[0]) - f64::from(a[0]);
    }
    assert!(
        path.segments
            .iter()
            .any(|[a, b]| a[1].abs() < 9.0 && b[0] <= -20.0)
    );
    assert!(
        path.segments
            .iter()
            .any(|[a, _]| a[1].abs() < 9.0 && a[0] >= 20.0)
    );
    rows.dedup();
    assert!(rows.windows(2).all(|row| row[1] - row[0] <= 3.0));
    assert!((path.length_mm - length).abs() < 1e-8);
}

#[test]
fn builds_both_islands_when_tool_clearance_separates_them() {
    let part = recognize(&demo().meshes).unwrap();
    let path = part.passes(0, 30.0, 6.0).unwrap();
    for [a, b] in &path.segments {
        assert!(b[0] < 0.0 || a[0] > 0.0);
    }
    assert!(path.segments.iter().any(|[_, b]| b[0] < 0.0));
    assert!(path.segments.iter().any(|[a, _]| a[0] > 0.0));
}

#[test]
fn picks_nearer_face_and_sees_through_window() {
    let upper = demo().meshes.remove(0);
    let mut lower = demo().meshes.remove(0);
    for p in &mut lower.vertices {
        p[0] += 20.0;
        p[2] -= 20.0;
    }
    let view = Mat4::look_at_rh(Vec3::new(0.0, 0.0, 50.0), Vec3::ZERO, Vec3::Y);
    let vp = Mat4::orthographic_rh(-80.0, 80.0, -50.0, 50.0, 1.0, 160.0) * view;
    let uv = |x: f32, y: f32| [(x + 80.0) / 160.0, (50.0 - y) / 100.0];
    let single = recognize(std::slice::from_ref(&upper)).unwrap();
    assert_eq!(single.pick(vp, uv(0.0, 0.0)), None);
    let part = recognize(&[lower, upper]).unwrap();
    assert_eq!(part.pick(vp, uv(40.0, 20.0)), Some(0));
    let lower_hit = &part.faces[part.pick(vp, uv(0.0, 0.0)).unwrap()];
    assert_eq!(lower_hit.body, 0);
    assert_eq!(lower_hit.z, -8.0);
    assert!(!lower_hit.eligible);
    assert_eq!(part.pick(vp, uv(70.0, 45.0)), None);
    assert_eq!(part.pick(Mat4::ZERO, uv(40.0, 20.0)), None);
}

#[test]
fn refuses_wall_huge_tool_and_open_shell() {
    let mut demo = demo();
    let part = recognize(&demo.meshes).unwrap();
    let wall = part.faces.iter().position(|f| f.normal[2] == 0.0).unwrap();
    assert!(part.passes(wall, 8.0, 3.0).is_err());
    assert!(part.passes(0, 60.0, 10.0).is_err());
    assert!(part.passes(0, f64::NAN, 1.0).is_err());
    assert!(part.passes(0, 8.0, 9.0).is_err());
    demo.meshes[0].vertices.truncate(93);
    let open = recognize(&demo.meshes).unwrap();
    assert!(open.faces.iter().all(|face| !face.eligible));
}

#[test]
fn refuses_invalid_and_oversized_geometry() {
    let mut demo = demo();
    demo.meshes[0].vertices[0][0] = f32::NAN;
    assert!(recognize(&demo.meshes).is_err());
    demo.meshes[0].vertices = vec![[0.0; 3]; 3];
    assert!(recognize(&demo.meshes).is_err());
    demo.meshes[0].vertices.resize(60_003, [0.0; 3]);
    assert!(recognize(&demo.meshes).is_err());
}

#[test]
fn canonical_normal_does_not_make_an_inward_top_eligible() {
    let mut demo = demo();
    for triangle in demo.meshes[0].vertices.as_chunks_mut::<3>().0 {
        triangle.swap(1, 2);
    }
    let part = recognize(&demo.meshes).unwrap();
    let top = part
        .faces
        .iter()
        .find(|f| f.normal[2] == 1.0 && f.z == 12.0)
        .unwrap();
    assert!(!top.eligible);
    assert!(top.reason.contains("Ориентация"));
}
