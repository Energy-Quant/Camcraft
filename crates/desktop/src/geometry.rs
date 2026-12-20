//! Machine kinematics and viewer camera, from the local machine and viewer design notes.
mod import;
mod primitives;
pub(crate) mod review;
use crate::types::{Camera, Document, Mesh, Mode, Node, Scene, View};
use glam::{Mat4, Vec3};
pub use import::read_model;
use std::path::Path;

pub fn transform(node: Node, pose: [f32; 5]) -> Mat4 {
    let [x, y, z, a, c] = pose.map(|v| if v.is_finite() { v } else { 0.0 });
    let aa = Mat4::from_translation(Vec3::Z * 80.) * Mat4::from_rotation_x(-a.to_radians());
    let cc =
        aa * Mat4::from_translation(Vec3::NEG_Z * 80.) * Mat4::from_rotation_z(-c.to_radians());
    let nose = cc.transform_point3(Vec3::new(x, y, z)) + Vec3::Z * 120.;
    match node {
        Node::A => aa,
        Node::C | Node::Support | Node::Model => cc,
        Node::Y => Mat4::from_translation(Vec3::new(0., nose.y, 0.)),
        Node::X => Mat4::from_translation(Vec3::new(nose.x, nose.y, 0.)),
        Node::Z | Node::Cutter | Node::Holder => Mat4::from_translation(nose),
        Node::Base => Mat4::IDENTITY,
    }
}

pub fn visible(node: Node, s: &Scene) -> bool {
    if s.mode == Mode::Model {
        return node == Node::Model;
    }
    match node {
        Node::Model => true,
        Node::Cutter | Node::Holder => s.tool,
        Node::Support | Node::C | Node::A => matches!(s.view, View::Table | View::Machine),
        Node::Base | Node::X | Node::Y | Node::Z => s.view == View::Machine,
    }
}

pub fn camera(doc: &Document, s: &Scene) -> Camera {
    let pose = if s.mode == Mode::Model {
        [0.; 5]
    } else if let Some(table) = review::pose(doc, s) {
        table
    } else {
        doc.history
            .as_ref()
            .and_then(|h| h.frames.get(s.frame))
            .map(|f| f.pose)
            .unwrap_or([0.; 5])
            .map(|v| if v.is_finite() { v } else { 0. })
    };
    let stock = if s.mode == Mode::Model {
        Mat4::IDENTITY
    } else {
        transform(Node::C, pose)
    };
    let center = if doc.history.is_some() {
        Vec3::new(0., 0., 40.)
    } else if doc.center.is_finite() {
        doc.center
    } else {
        Vec3::ZERO
    };
    let focus = stock.transform_point3(center);
    let a = Mat4::from_rotation_x(-pose[3].to_radians());
    let c = Mat4::from_rotation_z(-pose[4].to_radians());
    let aspect = (s.size[0].max(1) as f32 / s.size[1].max(1) as f32).clamp(0.01, 100.);
    let scale = (0.97 / aspect).max(1.);
    let radius = if doc.radius.is_finite() {
        doc.radius.clamp(0.0001, 1_000_000.)
    } else {
        100.
    };
    let model_scale = if doc.history.is_none() {
        radius / 100.
    } else {
        1.
    };
    let (target, mut offset, mut up) = match s.view {
        View::Table if review::pose(doc, s).is_some() => (
            stock.transform_point3(Vec3::Z * s.review_lift),
            Vec3::new(320., -110., 570.) * scale * (radius / 210.).max(1.),
            Vec3::Z,
        ),
        View::Table => (
            Vec3::new(0., 0., 90.),
            Vec3::new(330., -470., 210.) * scale,
            Vec3::Z,
        ),
        View::Machine => (
            Vec3::new(0., 0., 240.),
            Vec3::new(2100., -2600., 1460.) * scale,
            Vec3::Z,
        ),
        View::Top => (
            focus,
            stock.transform_vector3(Vec3::Z) * radius * 3. * scale,
            stock.transform_vector3(Vec3::Y),
        ),
        View::Front => (
            focus,
            stock.transform_vector3(Vec3::NEG_Y) * radius * 3. * scale,
            stock.transform_vector3(Vec3::Z),
        ),
        View::Right => (
            focus,
            stock.transform_vector3(Vec3::X) * radius * 3. * scale,
            stock.transform_vector3(Vec3::Z),
        ),
        View::Part => {
            let dir = if s.section {
                c.transform_vector3(Vec3::new(70., -260., 132.))
            } else {
                Vec3::new(114., -126., 252.) * 1.07
            };
            (
                focus,
                a.transform_vector3(dir) * scale * model_scale,
                a.transform_vector3(Vec3::Z),
            )
        }
    };
    let yaw = if s.yaw.is_finite() { s.yaw } else { 0. };
    let pitch = if s.pitch.is_finite() {
        s.pitch.clamp(-1.5, 1.5)
    } else {
        0.
    };
    let rot = Mat4::from_axis_angle(up.normalize_or_zero(), yaw);
    offset = rot.transform_vector3(offset);
    let right = (-offset).normalize_or_zero().cross(up).normalize_or_zero();
    if right.length_squared() > 0. {
        let r = Mat4::from_axis_angle(right, pitch);
        offset = r.transform_vector3(offset);
        up = r.transform_vector3(up);
    }
    let zoom = if s.zoom.is_finite() {
        s.zoom.clamp(0.02, 100.)
    } else {
        1.
    };
    offset /= zoom;
    let distance = offset.length().max(0.01);
    let right = (-offset).normalize_or_zero().cross(up).normalize_or_zero();
    let screen_up = right
        .cross((-offset).normalize_or_zero())
        .normalize_or_zero();
    let pixel = 2. * distance * (44_f32.to_radians() / 2.).tan() / s.size[1].max(1) as f32;
    let pan_x = if s.pan[0].is_finite() { s.pan[0] } else { 0. };
    let pan_y = if s.pan[1].is_finite() { s.pan[1] } else { 0. };
    let shift = -right * pan_x * pixel + screen_up * pan_y * pixel;
    let target = target + shift;
    let eye = target + offset;
    let view = Mat4::look_at_rh(eye, target, up);
    let projection = Mat4::perspective_rh(
        44_f32.to_radians(),
        aspect,
        (distance * 0.005).max(0.000001),
        distance + radius * 12. + if s.view == View::Machine { 5000. } else { 240. },
    );
    Camera {
        vp: projection * view,
        eye,
        stock,
    }
}

pub fn machine(dir: Option<&Path>) -> Result<Vec<Mesh>, String> {
    let mut meshes = primitives::machine();
    if let Some(dir) = dir {
        for (name, node, color) in [
            ("Base", Node::Base, [0.25, 0.29, 0.33]),
            ("Y_axis", Node::Y, [0.48, 0.53, 0.57]),
            ("X_axis", Node::X, [0.55, 0.60, 0.64]),
            ("Z_axis", Node::Z, [0.57, 0.62, 0.66]),
            ("A_axis", Node::A, [0.50, 0.55, 0.59]),
            ("C_axis", Node::C, [0.70, 0.74, 0.76]),
        ] {
            let path = dir.join(format!("{name}.stl"));
            let mut mesh = read_model(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            mesh.node = node;
            mesh.color = color;
            meshes.push(mesh);
        }
    }
    Ok(meshes)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kinematics() {
        let p = [10., 20., 30., 0., 0.];
        assert_eq!(
            transform(Node::C, p).transform_point3(Vec3::ZERO),
            Vec3::ZERO
        );
        assert_eq!(
            transform(Node::Cutter, p).transform_point3(Vec3::ZERO),
            Vec3::new(10., 20., 150.)
        );
    }
    #[test]
    fn visibility() {
        let mut s = Scene::default();
        assert!(visible(Node::Model, &s));
        assert!(!visible(Node::Base, &s));
        s.mode = Mode::Preview;
        s.view = View::Machine;
        assert!(visible(Node::Base, &s));
        s.tool = false;
        assert!(!visible(Node::Cutter, &s));
    }
    fn document(radius: f32, history: Option<crate::types::History>) -> Document {
        Document {
            name: String::new(),
            history,
            meshes: vec![],
            center: Vec3::ZERO,
            radius,
            has_machine: false,
            notes: vec![],
        }
    }
    #[test]
    fn model_camera_ignores_frame_pose() {
        use crate::types::{Frame, History};
        let frame = |pose| Frame {
            pose,
            removed: 0.,
            extra: 0.,
            gouge: 0.,
        };
        let doc = document(
            100.,
            Some(History {
                frames: vec![
                    frame([0.; 5]),
                    frame([-37.466, -91.829, 104., 42.018, -79.13]),
                ],
                labels: vec![],
                cells: vec![],
                dims: [0; 3],
                low: [0.; 3],
                pitch: 1.,
                radius: 3.,
                flute: 10.,
            }),
        );
        let mut scene = Scene {
            section: true,
            ..Scene::default()
        };
        let first = camera(&doc, &scene);
        scene.frame = 1;
        let second = camera(&doc, &scene);
        assert_eq!(first.vp, second.vp);
        assert_eq!(first.eye, second.eye);
    }
    #[test]
    fn combined_pose_positions_tool() {
        let pose = [-37.466, -91.829, 104., 42.018, -79.13];
        let tip = transform(Node::C, pose).transform_point3(Vec3::new(pose[0], pose[1], pose[2]));
        assert!((tip - Vec3::new(83.116, -24.136, 134.050)).length() < 0.002);
        let nose = transform(Node::Cutter, pose).transform_point3(Vec3::ZERO);
        assert!((nose - tip - Vec3::Z * 120.).length() < 0.002);
    }
    #[test]
    fn top_fits_small_model() {
        let doc = document(0.5, None);
        let scene = Scene {
            view: View::Top,
            size: [400, 800],
            ..Scene::default()
        };
        let cam = camera(&doc, &scene);
        let distance = cam.eye.distance(doc.center);
        assert!((distance - 0.5 * 3. * (0.97_f32 / 0.5)).abs() < 0.0001);
        let edge = cam.vp.project_point3(Vec3::new(0.5, 0., 0.));
        assert!(edge.x.abs() < 1. && edge.z >= 0. && edge.z <= 1.);
    }
}
