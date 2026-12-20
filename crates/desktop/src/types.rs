//! Native viewer contract, from CamCraft's impeller example and local design notes.
use glam::{Mat4, Vec3};
use std::path::PathBuf;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Part,
    Table,
    Machine,
    Top,
    Front,
    Right,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Model,
    Preview,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub pose: [f32; 5],
    pub removed: f64,
    pub extra: f64,
    pub gouge: f64,
}
#[derive(Debug, Clone)]
pub struct Label {
    pub stage: String,
    pub blade: i32,
    pub motion: String,
}
pub struct History {
    pub frames: Vec<Frame>,
    pub labels: Vec<Label>,
    pub cells: Vec<u32>,
    pub dims: [u32; 3],
    pub low: [f32; 3],
    pub pitch: f32,
    pub radius: f32,
    pub flute: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Node {
    Base,
    X,
    Y,
    Z,
    A,
    C,
    Support,
    Cutter,
    Holder,
    Model,
}
pub struct Mesh {
    pub node: Node,
    pub vertices: Vec<[f32; 3]>,
    pub color: [f32; 3],
}
pub struct Document {
    pub name: String,
    pub history: Option<History>,
    pub meshes: Vec<Mesh>,
    pub center: Vec3,
    pub radius: f32,
    pub has_machine: bool,
    pub notes: Vec<String>,
}
#[derive(Default)]
pub struct Overlay {
    pub fill: Vec<[f32; 3]>,
    pub edges: Vec<[f32; 3]>,
    pub cuts: Vec<[f32; 3]>,
    pub links: Vec<[f32; 3]>,
    pub approaches: Vec<[f32; 3]>,
    /// Independent line pairs in the part's coordinates, not face-clipped cuts or stock.
    pub fixture: Vec<[f32; 3]>,
    pub checked_fixture: bool,
    pub construction: Vec<[f32; 3]>,
    pub isolated: Option<Document>,
}
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub input: Option<PathBuf>,
    pub machine: Option<PathBuf>,
    pub demo: bool,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub view: View,
    pub mode: Mode,
    /// Manual table review only: A/C in degrees and lift along the table normal in mm.
    pub review_ac: [f32; 2],
    pub review_lift: f32,
    pub frame: usize,
    pub allowance: bool,
    pub section: bool,
    pub path: bool,
    pub tool: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub pan: [f32; 2],
    pub size: [u32; 2],
    pub overlay_revision: u64,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            view: View::Part,
            mode: Mode::Model,
            review_ac: [0.; 2],
            review_lift: 0.,
            frame: 0,
            allowance: false,
            section: false,
            path: false,
            tool: true,
            yaw: 0.,
            pitch: 0.,
            zoom: 1.,
            pan: [0.; 2],
            size: [960, 680],
            overlay_revision: 0,
        }
    }
}
pub struct Camera {
    pub vp: Mat4,
    pub eye: Vec3,
    pub stock: Mat4,
}
