//! Procedural support and tool meshes, from the local machine dimensions.
use crate::types::{Mesh, Node};
use std::f32::consts::TAU;

fn surface(node: Node, color: [f32; 3], profile: &[(f32, f32)]) -> Mesh {
    let mut vertices = Vec::new();
    let segments = 48;
    for pair in profile.windows(2) {
        let [(z0, r0), (z1, r1)] = [pair[0], pair[1]];
        for i in 0..segments {
            let a = TAU * i as f32 / segments as f32;
            let b = TAU * (i + 1) as f32 / segments as f32;
            let p = |z: f32, r: f32, t: f32| [r * t.cos(), r * t.sin(), z];
            let (a0, b0, a1, b1) = (p(z0, r0, a), p(z0, r0, b), p(z1, r1, a), p(z1, r1, b));
            if r0 > 0. {
                vertices.extend([a0, b0, b1]);
            }
            if r1 > 0. {
                vertices.extend([a0, b1, a1]);
            }
        }
    }
    Mesh {
        node,
        color,
        vertices,
    }
}
fn cylinder(node: Node, color: [f32; 3], z0: f32, z1: f32, r0: f32, r1: f32) -> Mesh {
    surface(node, color, &[(z0, 0.), (z0, r0), (z1, r1), (z1, 0.)])
}
pub fn machine() -> Vec<Mesh> {
    let gold = [0.82, 0.64, 0.24];
    let steel = [0.61, 0.66, 0.70];
    let mut ball = Vec::new();
    for i in 0..=12 {
        let t = std::f32::consts::FRAC_PI_2 * i as f32 / 12.;
        ball.push((-117. - 3. * t.cos(), 3. * t.sin()));
    }
    ball.push((-98., 3.));
    ball.push((-98., 0.));
    vec![
        cylinder(Node::Support, [0.65, 0.70, 0.73], 0., 14., 70., 72.),
        surface(Node::Cutter, gold, &ball),
        cylinder(Node::Cutter, gold, -98., -70., 3., 3.),
        cylinder(Node::Holder, steel, -70., -45., 7., 7.),
        cylinder(Node::Holder, [0.43, 0.48, 0.52], -70., -66., 7.6, 7.6),
        cylinder(Node::Holder, steel, -45., 0., 15., 15.),
    ]
}
