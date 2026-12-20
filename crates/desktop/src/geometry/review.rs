//! Manual HNC-848-D review of the active part, from the local machine and viewer design notes.
use super::transform;
use crate::types::{Document, Mesh, Mode, Node, Scene, View};
use glam::{Mat4, Vec3};
use std::path::Path;

const MACHINE_NODES: [Node; 6] = [Node::Base, Node::X, Node::Y, Node::Z, Node::A, Node::C];

pub(crate) fn load_machine(dir: Option<&Path>) -> Result<Vec<Mesh>, String> {
    let dir = dir
        .filter(|path| path.is_dir())
        .ok_or("Укажите каталог STL станка через --machine.")?;
    // The history loader also creates a support and tool, and its errors include file paths.
    let meshes = super::machine(Some(dir))
        .map_err(|_| "Не удалось загрузить шесть STL станка. Проверьте --machine.")?;
    machine_group(meshes)
}

fn machine_group(mut meshes: Vec<Mesh>) -> Result<Vec<Mesh>, String> {
    meshes.retain(|m| MACHINE_NODES.contains(&m.node));
    if meshes.len() != MACHINE_NODES.len()
        || !MACHINE_NODES.iter().all(|node| {
            meshes
                .iter()
                .any(|m| m.node == *node && !m.vertices.is_empty())
        })
    {
        return Err("Нужен один STL для каждого узла: Base, X, Y, Z, A, C.".into());
    }
    Ok(meshes)
}

pub(crate) fn pose(doc: &Document, s: &Scene) -> Option<[f32; 5]> {
    (doc.history.is_none()
        && doc.has_machine
        && s.mode == Mode::Preview
        && matches!(s.view, View::Table | View::Machine))
    .then_some([0., 0., 0., s.review_ac[0], s.review_ac[1]])
}

/// The bottom centre of the original part, independent of machine and overlay bounds.
pub(crate) struct Mount {
    origin: Vec3,
    height: f32,
}

impl Mount {
    pub(crate) fn new(doc: &Document) -> Option<Self> {
        if doc.history.is_some() || !doc.has_machine {
            return None;
        }
        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = Vec3::splat(f32::NEG_INFINITY);
        for mesh in doc.meshes.iter().filter(|m| m.node == Node::Model) {
            for &vertex in &mesh.vertices {
                let point = Vec3::from_array(vertex);
                if !point.is_finite() {
                    return None;
                }
                low = low.min(point);
                high = high.max(point);
            }
        }
        let height = high.z - low.z;
        if !height.is_finite() {
            return None;
        }
        let origin = -Vec3::new(low.x.midpoint(high.x), low.y.midpoint(high.y), low.z);
        Some(Self { origin, height })
    }

    pub(crate) fn place(&self, table: [f32; 5], lift: f32) -> Result<Placement, String> {
        if !lift.is_finite() || table.iter().any(|v| !v.is_finite()) {
            return Err("Некорректный угол A/C или подъём детали.".into());
        }
        let model =
            transform(Node::C, table) * Mat4::from_translation(self.origin + Vec3::Z * lift);
        let park = self.height + lift + 90.;
        if !model.is_finite() || !park.is_finite() {
            return Err("Положение детали выходит за пределы обзора.".into());
        }
        Ok(Placement {
            model,
            table,
            // No RTCP in manual review. transform() already accounts for the spindle nose.
            carriage: [0., 0., park, 0., 0.],
        })
    }
}

pub(crate) struct Placement {
    pub(crate) model: Mat4,
    table: [f32; 5],
    carriage: [f32; 5],
}

impl Placement {
    pub(crate) fn at_pose(pose: [f32; 5]) -> Self {
        Self {
            model: transform(Node::Model, pose),
            table: pose,
            carriage: pose,
        }
    }

    pub(crate) fn mesh(&self, node: Node) -> Mat4 {
        match node {
            Node::Model => self.model,
            Node::X | Node::Y | Node::Z => transform(node, self.carriage),
            _ => transform(node, self.table),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{camera, visible};
    use crate::types::{Frame, History};

    fn machine_mesh(node: Node) -> Mesh {
        Mesh {
            node,
            vertices: vec![[-800., -500., -900.], [700., 0., 0.], [0., 1200., 500.]],
            color: [0.; 3],
        }
    }

    fn workpiece() -> Document {
        let mut meshes = Vec::from(MACHINE_NODES.map(machine_mesh));
        for vertices in [
            vec![[30., -40., 8.], [70., -40., 8.], [30., -10., 8.]],
            vec![[40., -5., 28.], [60., 0., 28.], [30., 0., 28.]],
        ] {
            meshes.push(Mesh {
                node: Node::Model,
                vertices,
                color: [0.; 3],
            });
        }
        Document {
            name: String::new(),
            history: None,
            meshes,
            center: Vec3::ZERO,
            radius: 100.,
            has_machine: true,
            notes: Vec::new(),
        }
    }

    #[test]
    fn table_review_keeps_the_top_visible_through_the_manual_sweep() {
        let doc = workpiece();
        for a in [-60., -30., 0., 30., 60.] {
            let scene = Scene {
                view: View::Table,
                mode: Mode::Preview,
                review_lift: 12.,
                review_ac: [a, 30.],
                size: [1180, 640],
                ..Scene::default()
            };
            let cam = camera(&doc, &scene);
            let center = cam.stock.transform_point3(Vec3::Z * scene.review_lift);
            let normal = cam.stock.transform_vector3(Vec3::Z);
            assert!(
                (cam.eye - center).normalize_or_zero().dot(normal) > 0.25,
                "edge-on at A={a}"
            );
        }
    }

    #[test]
    fn only_complete_machine_without_sample_or_tools_is_accepted() -> Result<(), String> {
        assert!(load_machine(None).is_err_and(|e| e.contains("--machine")));
        let mut meshes = Vec::from(MACHINE_NODES.map(machine_mesh));
        meshes.extend([Node::Support, Node::Cutter, Node::Holder, Node::Model].map(machine_mesh));
        let mut group = machine_group(meshes)?;
        assert_eq!(
            group.iter().map(|m| m.node).collect::<Vec<_>>(),
            [Node::Base, Node::X, Node::Y, Node::Z, Node::A, Node::C]
        );
        group[0].node = Node::X;
        assert!(machine_group(group).is_err());
        let mut missing = Vec::from(MACHINE_NODES.map(machine_mesh));
        missing.truncate(5);
        assert!(machine_group(missing).is_err());
        Ok(())
    }

    #[test]
    fn mount_centres_all_model_meshes_and_ignores_machine_bounds() -> Result<(), String> {
        let mount = Mount::new(&workpiece()).ok_or("Нет основания")?;
        let placement = mount.place([0.; 5], 0.)?;
        let bottom = Vec3::new(50., -20., 8.);
        assert_eq!(placement.model.transform_point3(bottom), Vec3::ZERO);
        assert_eq!(
            placement.model.transform_point3(bottom + Vec3::Z * 20.),
            Vec3::Z * 20.
        );
        assert_eq!(placement.mesh(Node::C), Mat4::IDENTITY);
        Ok(())
    }

    #[test]
    fn lift_and_rotations_act_about_the_table_not_the_parked_spindle() -> Result<(), String> {
        let doc = workpiece();
        let scene = Scene {
            view: View::Machine,
            mode: Mode::Preview,
            review_ac: [90., 90.],
            review_lift: 12.,
            ..Scene::default()
        };
        let table = pose(&doc, &scene).ok_or("Нет поворота")?;
        let mount = Mount::new(&doc).ok_or("Нет основания")?;
        let placed = mount.place(table, scene.review_lift)?;
        // Local (5, 7, 4) -> lift by 12, C -90°, then A -90° about Z=80.
        let point = placed
            .mesh(Node::Model)
            .transform_point3(Vec3::new(55., -13., 12.));
        assert!(point.distance(Vec3::new(7., -64., 85.)) < 0.0001);
        assert_eq!(placed.mesh(Node::A), transform(Node::A, table));
        for node in [Node::Base, Node::X, Node::Y] {
            assert_eq!(placed.mesh(node), Mat4::IDENTITY);
        }
        let nose = placed.mesh(Node::Z).transform_point3(Vec3::ZERO);
        assert_eq!(nose, Vec3::new(0., 0., 242.));
        let initial = camera(&doc, &scene);
        let moved = camera(
            &doc,
            &Scene {
                zoom: 1.5,
                yaw: 0.2,
                pitch: -0.4,
                ..scene
            },
        );
        assert_ne!(initial.eye, moved.eye);
        assert_eq!(initial.stock, moved.stock);
        assert_eq!(initial.stock, placed.mesh(Node::C));
        Ok(())
    }

    #[test]
    fn manual_review_only_in_machine_and_table_previews() {
        let mut doc = workpiece();
        let mut s = Scene {
            review_ac: [45., 30.],
            ..Scene::default()
        };
        for view in [View::Table, View::Machine] {
            s.view = view;
            s.mode = Mode::Model;
            assert!(pose(&doc, &s).is_none());
            assert!(visible(Node::Model, &s));
            assert!(MACHINE_NODES.iter().all(|n| !visible(*n, &s)));
            assert_eq!(camera(&doc, &s).stock, Mat4::IDENTITY);
            s.mode = Mode::Preview;
            assert_eq!(pose(&doc, &s), Some([0., 0., 0., 45., 30.]));
            assert!(visible(Node::Model, &s));
            for node in MACHINE_NODES {
                assert_eq!(
                    visible(node, &s),
                    view == View::Machine || matches!(node, Node::A | Node::C)
                );
            }
        }
        for view in [View::Part, View::Top, View::Front, View::Right] {
            s.view = view;
            assert!(pose(&doc, &s).is_none());
            assert!(MACHINE_NODES.iter().all(|n| !visible(*n, &s)));
            assert_eq!(camera(&doc, &s).stock, Mat4::IDENTITY);
        }
        s.view = View::Machine;
        doc.has_machine = false;
        assert!(pose(&doc, &s).is_none());
        assert!(Mount::new(&doc).is_none());
    }

    #[test]
    fn invalid_manual_input_never_reaches_the_table() -> Result<(), String> {
        let mount = Mount::new(&workpiece()).ok_or("Нет основания")?;
        for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(mount.place([0., 0., 0., invalid, 0.], 0.).is_err());
            assert!(mount.place([0., 0., 0., 0., invalid], 0.).is_err());
            assert!(mount.place([0.; 5], invalid).is_err());
        }
        Ok(())
    }

    #[test]
    fn recording_keeps_its_original_pose_and_rtcp() {
        let mut doc = workpiece();
        let recorded = [11., -15., 18., -30., 25.];
        doc.history = Some(History {
            frames: vec![Frame {
                pose: recorded,
                removed: 0.,
                extra: 0.,
                gouge: 0.,
            }],
            labels: vec![],
            cells: vec![],
            dims: [1; 3],
            low: [0.; 3],
            pitch: 1.,
            radius: 2.,
            flute: 5.,
        });
        let s = Scene {
            view: View::Machine,
            mode: Mode::Preview,
            review_ac: [90., 90.],
            review_lift: f32::NAN,
            ..Scene::default()
        };
        assert!(Mount::new(&doc).is_none());
        assert!(pose(&doc, &s).is_none());
        assert_eq!(camera(&doc, &s).stock, transform(Node::C, recorded));
        let placed = Placement::at_pose(recorded);
        for node in [Node::Model, Node::X, Node::Y, Node::Z, Node::Cutter] {
            assert_eq!(placed.mesh(node), transform(node, recorded));
        }
    }
}
