//! Face inspection and planar drafting over CamCraft's feature and region geometry.

use crate::types::{Document, Mesh};
use glam::{DVec3, DVec4, Mat4};

mod demo;
mod passes;
mod recognition;

#[cfg(test)]
mod tests;

pub struct Part {
    pub faces: Vec<Face>,
    /// First model body with open edges or inconsistent seams, in mesh_bodies order.
    pub(crate) open_body: Option<usize>,
    triangles: Vec<LocatedTriangle>,
}

pub struct Face {
    pub id: u64,
    pub body: usize,
    pub area: f64,
    pub normal: [f64; 3],
    pub z: f64,
    pub holes: usize,
    pub eligible: bool,
    pub reason: String,
    facets: Vec<usize>,
    edges: Vec<[f32; 3]>,
    surface: Option<passes::Surface>,
}

pub struct Passes {
    pub segments: Vec<[[f32; 3]; 2]>,
    pub length_mm: f64,
}

pub(crate) type Facet = [[f32; 3]; 3];

struct LocatedTriangle {
    vertices: Facet,
    face: usize,
}

pub fn demo() -> Document {
    demo::plate()
}

pub fn recognize(meshes: &[Mesh]) -> Result<Part, String> {
    recognition::recognize(meshes)
}

impl Part {
    /// The original model triangles, not welded boundaries or display overlays.
    /// Recognition appends each model body in input order, then sorts only faces.
    pub(crate) fn mesh_bodies(&self) -> Result<Vec<Vec<Facet>>, String> {
        let mut bodies = Vec::new();
        for triangle in &self.triangles {
            let face = self
                .faces
                .get(triangle.face)
                .ok_or("Треугольник не привязан к грани детали.")?;
            if face.body == bodies.len() {
                bodies.push(Vec::new());
            }
            bodies
                .get_mut(face.body)
                .ok_or("Нарушена нумерация тел детали.")?
                .push(triangle.vertices);
        }
        Ok(bodies)
    }

    pub fn pick(&self, model_vp: Mat4, uv: [f32; 2]) -> Option<usize> {
        if !uv.iter().all(|v| (0.0..=1.0).contains(v)) {
            return None;
        }
        let matrix = model_vp.as_dmat4();
        let determinant = matrix.determinant();
        if !determinant.is_finite() || determinant == 0.0 {
            return None;
        }
        let inverse = matrix.inverse();
        let unproject = |depth| {
            let p = inverse
                * DVec4::new(
                    2.0 * f64::from(uv[0]) - 1.0,
                    1.0 - 2.0 * f64::from(uv[1]),
                    depth,
                    1.0,
                );
            let world = p.truncate() / p.w;
            (p.w > 0.0 && world.is_finite()).then_some(world)
        };
        let near = unproject(0.0)?;
        let ray = unproject(1.0)? - near;
        let direction = ray.try_normalize()?;
        let mut closest = ray.length();
        let mut picked = None;
        for triangle in &self.triangles {
            if let Some(distance) = ray_hit(near, direction, triangle.vertices)
                && distance <= closest
                && (picked.is_none() || distance < closest)
            {
                closest = distance;
                picked = Some(triangle.face);
            }
        }
        picked
    }

    pub fn highlight(&self, face: usize) -> Vec<[f32; 3]> {
        self.faces
            .get(face)
            .into_iter()
            .flat_map(|face| &face.facets)
            .flat_map(|&facet| self.triangles[facet].vertices)
            .collect()
    }

    pub fn outline(&self, face: usize) -> Vec<[f32; 3]> {
        self.faces
            .get(face)
            .map_or_else(Vec::new, |face| face.edges.clone())
    }

    pub fn passes(&self, face: usize, diameter: f64, ae: f64) -> Result<Passes, String> {
        let face = self
            .faces
            .get(face)
            .ok_or_else(|| "Выберите грань для построения проходов.".to_owned())?;
        let surface = face.surface.as_ref().ok_or_else(|| face.reason.clone())?;
        surface.passes(diameter, ae)
    }
}

/// Möller–Trumbore ray/triangle intersection. The viewer renders both sides.
fn ray_hit(origin: DVec3, direction: DVec3, vertices: [[f32; 3]; 3]) -> Option<f64> {
    let [a, b, c] = vertices.map(point);
    let ab = b - a;
    let ac = c - a;
    let p = direction.cross(ac);
    let det = ab.dot(p);
    if det.abs() <= 1e-12 * ab.cross(ac).length() {
        return None;
    }
    let from_a = origin - a;
    let u = from_a.dot(p) / det;
    let q = from_a.cross(ab);
    let v = direction.dot(q) / det;
    let distance = ac.dot(q) / det;
    (u >= -1e-12 && v >= -1e-12 && u + v <= 1.0 + 1e-12 && distance >= 0.0).then_some(distance)
}

fn point(vertex: [f32; 3]) -> DVec3 {
    DVec3::from_array(vertex.map(f64::from))
}
