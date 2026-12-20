//! Display meshes from CamCraft catalog dimensions and standard cutter tip profiles.
use crate::types::{Mesh, Node};
use camcraft_tools::{
    holder_library::{Clamp, HolderEntry},
    tools::{Tool, ToolKind},
};
use std::f64::consts::{FRAC_PI_2, TAU};

const SLICES: usize = 96;
type Point = [f32; 3];

pub(super) fn assembly(tool: &Tool, holder: &HolderEntry, nose: f64) -> Result<Vec<Mesh>, String> {
    let mut profile = holder
        .points(nose, holder.gauge_len)
        .map_err(|error| format!("Не удалось построить профиль держателя: {error}"))?;
    let taper = holder
        .taper
        .ok_or("В каталоге отсутствует конус держателя.")?;
    let front = nose + holder.gauge_len - taper.front_face();
    let nut_top = match holder.clamp {
        Clamp::Er(er) => nose + er.nut_len,
        _ => nose,
    };
    let shank_r = tool.shank_d * 0.5;
    // The projected shank fills the central bore at the nose.
    if let Some(first) = profile.first_mut() {
        first.r = shank_r;
    }

    let mut flange = display_mesh([0.60, 0.66, 0.72]);
    let mut body = display_mesh([0.40, 0.47, 0.56]);
    let mut nut = display_mesh([0.26, 0.33, 0.39]);
    for pair in profile.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let mesh = if a.z >= front {
            &mut flange
        } else if b.z <= nut_top {
            &mut nut
        } else {
            &mut body
        };
        connect(mesh, &circle(a.z, a.r), &circle(b.z, b.r));
    }

    let (mut cutter, last) = fluted(tool);
    let mut shaft = display_mesh([0.70, 0.73, 0.76]);
    let shank_at_flute = circle(tool.flute_len, shank_r);
    // Full radius at the end of the flute runout, without a gap or duplicate face.
    connect(&mut cutter, &last, &shank_at_flute);
    connect(&mut shaft, &shank_at_flute, &circle(nose, shank_r));

    let meshes: Vec<_> = [flange, body, nut, shaft, cutter]
        .into_iter()
        .filter(|mesh| !mesh.vertices.is_empty())
        .collect();
    if meshes
        .iter()
        .flat_map(|mesh| &mesh.vertices)
        .flatten()
        .any(|x| !x.is_finite())
    {
        return Err("Модель сборки содержит недопустимые координаты.".into());
    }
    Ok(meshes)
}

fn fluted(tool: &Tool) -> (Mesh, [Point; SLICES]) {
    let r = tool.diameter * 0.5;
    let (tip_height, tip_base) = match tool.kind {
        ToolKind::BallNose => (r, 0.0),
        ToolKind::BullNose => (tool.corner_r, r - tool.corner_r),
        ToolKind::Drill => (r / (0.5 * tool.tip_angle.to_radians()).tan(), 0.0),
        _ => (0.0, r),
    };
    let helix = tool
        .catalog
        .helix_deg
        .filter(|angle| (0.0..=60.0).contains(angle))
        .unwrap_or(30.0);
    let slope = helix.to_radians().tan() / r;
    let handedness = if tool.cutter_hand.is_right() {
        1.0
    } else {
        -1.0
    };
    let teeth = f64::from(tool.flutes.unwrap_or(2));
    let ring = |z: f64, radius: f64| {
        let phase = handedness * slope * z;
        let runout = ((tool.flute_len - z) / r).clamp(0.0, 1.0);
        std::array::from_fn(|i| {
            let angle = azimuth(i);
            let groove = (0.5 - 0.5 * (teeth * (angle - phase)).cos()).powi(3);
            // Retain full cutting radius on the lands and fade relief at the shank.
            vertex(z, radius * (1.0 - 0.24 * runout * groove), angle)
        })
    };
    let mut mesh = display_mesh([0.69, 0.52, 0.29]);
    let mut last = ring(0.0, tip_base);
    connect(&mut mesh, &circle(0.0, 0.0), &last);
    if tip_height > 0.0 {
        for step in 1..=24 {
            let t = f64::from(step) / 24.0;
            let (z, radius) = if tool.kind == ToolKind::Drill {
                (tip_height * t, r * t)
            } else {
                let (sin, cos) = (t * FRAC_PI_2).sin_cos();
                (tip_height * (1.0 - cos), tip_base + tip_height * sin)
            };
            let next = ring(z, radius);
            connect(&mut mesh, &last, &next);
            last = next;
        }
    }

    let span = tool.flute_len - tip_height;
    let steps = ((slope * span * teeth * 8.0).ceil() as usize).clamp(32, 256);
    for step in 1..=steps {
        let z = tip_height + span * step as f64 / steps as f64;
        let next = ring(z, r);
        connect(&mut mesh, &last, &next);
        last = next;
    }
    (mesh, last)
}

fn display_mesh(color: [f32; 3]) -> Mesh {
    Mesh {
        node: Node::Model,
        vertices: Vec::new(),
        color,
    }
}

fn azimuth(i: usize) -> f64 {
    TAU * i as f64 / SLICES as f64
}

fn vertex(z: f64, r: f64, angle: f64) -> Point {
    let (sin, cos) = angle.sin_cos();
    [(r * cos) as f32, (r * sin) as f32, z as f32]
}

fn circle(z: f64, r: f64) -> [Point; SLICES] {
    std::array::from_fn(|i| vertex(z, r, azimuth(i)))
}

fn connect(mesh: &mut Mesh, low: &[Point; SLICES], high: &[Point; SLICES]) {
    for i in 0..SLICES {
        let next = (i + 1) % SLICES;
        let (a, b, c, d) = (low[i], low[next], high[next], high[i]);
        if a != b && b != c && c != a {
            mesh.vertices.extend([a, b, c]);
        }
        if a != c && c != d && d != a {
            mesh.vertices.extend([a, c, d]);
        }
    }
}
