//! Original rectangular plate with a through-window, using a shared vertex lattice.

use crate::types::{Document, Mesh, Node};
use glam::Vec3;

pub(super) fn plate() -> Document {
    let outer = [[-50.0, -35.0], [50.0, -35.0], [50.0, 35.0], [-50.0, 35.0]];
    let inner = [[-16.0, -10.0], [16.0, -10.0], [16.0, 10.0], [-16.0, 10.0]];
    let layer = |ring: [[f32; 2]; 4], z| ring.map(|[x, y]| [x, y, z]);
    let low = layer(outer, 0.0);
    let high = layer(outer, 12.0);
    let hole_low = layer(inner, 0.0);
    let hole_high = layer(inner, 12.0);
    let mut vertices = Vec::with_capacity(96);
    let mut quad = |a, b, c, d| vertices.extend([a, b, c, a, c, d]);
    for i in 0..4 {
        let j = (i + 1) % 4;
        quad(high[i], high[j], hole_high[j], hole_high[i]);
        quad(low[j], low[i], hole_low[i], hole_low[j]);
        quad(low[i], low[j], high[j], high[i]);
        quad(hole_low[j], hole_low[i], hole_high[i], hole_high[j]);
    }
    Document {
        name: "Демо · алюминиевая плита".into(),
        history: None,
        meshes: vec![Mesh {
            node: Node::Model,
            vertices,
            color: [0.61, 0.68, 0.75],
        }],
        center: Vec3::new(0.0, 0.0, 6.0),
        radius: Vec3::new(50.0, 35.0, 6.0).length(),
        has_machine: false,
        notes: Vec::new(),
    }
}
