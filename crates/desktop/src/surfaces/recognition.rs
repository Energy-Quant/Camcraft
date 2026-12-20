//! Mesh face grouping uses CamCraft feature topology; eligibility uses original facets.

use super::{Face, LocatedTriangle, Part, passes::Surface, point};
use crate::types::{Mesh, Node};
use camcraft_geometry::{
    geo2d::SCALE,
    geometry::{
        Point3, Triangle,
        feature::{Face as Feature, FaceKind, Features, LoopKind, face_rings, features_of_facets},
    },
};
use std::collections::{HashMap, hash_map::Entry};

const MAX_BODIES: usize = 128;
const MAX_TRIANGLES: usize = 20_000;
const COORD_LIMIT_MM: f32 = 10_000.0;
const MAX_BOUNDARY_VERTICES: usize = 512;

type Key = [i64; 3];

pub(super) fn recognize(meshes: &[Mesh]) -> Result<Part, String> {
    let bodies = meshes
        .iter()
        .filter(|mesh| mesh.node == Node::Model)
        .enumerate();
    let mut count = 0usize;
    let mut max_z = f32::NEG_INFINITY;
    let mut inspected = Vec::new();
    for (body, mesh) in bodies {
        if inspected.len() == MAX_BODIES {
            return Err(format!("Для анализа допустимо не более {MAX_BODIES} тел."));
        }
        let vertices = &mesh.vertices;
        if vertices.is_empty() || !vertices.len().is_multiple_of(3) {
            return Err(format!(
                "Тело {} содержит пустой или неполный список треугольников.",
                body + 1
            ));
        }
        count = count.saturating_add(vertices.len() / 3);
        if count > MAX_TRIANGLES {
            return Err(format!(
                "Модель слишком подробная. Для анализа допустимо до {MAX_TRIANGLES} треугольников."
            ));
        }
        for &[x, y, z] in vertices {
            if [x, y, z]
                .iter()
                .any(|v| !v.is_finite() || v.abs() > COORD_LIMIT_MM)
            {
                return Err(format!(
                    "Координаты тела {} должны быть конечными и не выходить за ±{COORD_LIMIT_MM} мм.",
                    body + 1
                ));
            }
            max_z = max_z.max(z);
        }
        inspected.push((body, vertices));
    }
    if inspected.is_empty() {
        return Err("В документе нет тел для анализа поверхностей.".into());
    }

    let mut triangles = Vec::with_capacity(count);
    let mut faces = Vec::new();
    let mut open_body = None;
    for (body, vertices) in inspected {
        let closed = collect_body(body, vertices, max_z, &mut triangles, &mut faces)?;
        if !closed && open_body.is_none() {
            open_body = Some(body);
        }
    }

    let mut indexed: Vec<_> = faces.into_iter().enumerate().collect();
    indexed.sort_by(|(_, a), (_, b)| {
        b.eligible
            .cmp(&a.eligible)
            .then_with(|| b.area.total_cmp(&a.area))
            .then_with(|| a.body.cmp(&b.body))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut remap = vec![0; indexed.len()];
    let faces = indexed
        .into_iter()
        .enumerate()
        .map(|(new, (old, face))| {
            remap[old] = new;
            face
        })
        .collect();
    for triangle in &mut triangles {
        triangle.face = remap[triangle.face];
    }
    Ok(Part {
        faces,
        open_body,
        triangles,
    })
}

fn collect_body(
    body: usize,
    vertices: &[[f32; 3]],
    max_z: f32,
    triangles: &mut Vec<LocatedTriangle>,
    faces: &mut Vec<Face>,
) -> Result<bool, String> {
    let mut positions = HashMap::new();
    let mut incidence = HashMap::<_, (u8, i8)>::new();
    let mut exact_seams = true;
    let mut facets = Vec::with_capacity(vertices.len() / 3);
    for (i, &corners) in vertices.as_chunks::<3>().0.iter().enumerate() {
        let [a, b, c] = corners.map(point);
        if (b - a).cross(c - a).length_squared() == 0.0 {
            return Err(format!(
                "Нулевая площадь треугольника {} в теле {}.",
                i + 1,
                body + 1
            ));
        }
        let [ka, kb, kc] = corners.map(weld);
        for (key, vertex) in [ka, kb, kc].into_iter().zip(corners) {
            match positions.entry(key) {
                Entry::Vacant(slot) => {
                    slot.insert(vertex);
                }
                Entry::Occupied(slot) => exact_seams &= *slot.get() == vertex,
            }
        }
        for (p, q) in [(ka, kb), (kb, kc), (kc, ka)] {
            if p == q {
                return Err(format!(
                    "Ребро треугольника {} в теле {} меньше точности распознавания.",
                    i + 1,
                    body + 1
                ));
            }
            let (key, direction) = if p < q { ((p, q), 1) } else { ((q, p), -1) };
            let (count, balance) = incidence.entry(key).or_default();
            if *count == 2 {
                return Err(format!(
                    "В теле {} к одному ребру примыкают более двух треугольников.",
                    body + 1
                ));
            }
            *count += 1;
            *balance += direction;
        }
        facets.push(Triangle::new(
            Point3::new(a.x, a.y, a.z),
            Point3::new(b.x, b.y, b.z),
            Point3::new(c.x, c.y, c.z),
        ));
    }
    let closed = exact_seams
        && incidence
            .values()
            .all(|&(count, balance)| count == 2 && balance == 0);
    let features = features_of_facets(&facets);
    let face_base = faces.len();
    let triangle_base = triangles.len();
    let originals: Vec<_> = features
        .verts
        .iter()
        .map(|vertex| {
            positions
                .get(&weld_f64(*vertex))
                .copied()
                .ok_or("Не найдена исходная вершина контура.")
        })
        .collect::<Result<_, _>>()?;
    let corners = vertices.as_chunks::<3>().0;
    for (i, feature) in features.faces.iter().enumerate() {
        if feature.kind == FaceKind::Degenerate {
            return Err(format!(
                "В теле {} есть треугольник, вырожденный на сетке распознавания.",
                body + 1
            ));
        }
        let mut z_min = f32::INFINITY;
        let mut z_max = f32::NEG_INFINITY;
        let mut area = 0.0;
        let mut upward = true;
        for &facet in &feature.facets {
            let vertices = corners[facet as usize];
            let [a, b, c] = vertices.map(point);
            let vector = (b - a).cross(c - a);
            area += vector.length() * 0.5;
            upward &= vector.z > 0.0;
            for [_, _, z] in vertices {
                z_min = z_min.min(z);
                z_max = z_max.max(z);
            }
        }
        let ring_size: usize = feature.loops.iter().map(|l| l.verts.len()).sum();
        let rings = (ring_size <= MAX_BOUNDARY_VERTICES)
            .then(|| face_rings(&features, i))
            .flatten();
        let holes = rings.as_ref().map_or_else(
            || {
                feature
                    .loops
                    .iter()
                    .filter(|l| l.kind == LoopKind::Hole)
                    .count()
            },
            |(_, holes)| holes.len(),
        );
        let surface =
            eligible(feature, closed, z_min == max_z && z_max == max_z, upward).and_then(|()| {
                let (outer, holes) = rings.ok_or_else(|| {
                    if ring_size > MAX_BOUNDARY_VERTICES {
                        format!("В контурах площадки более {MAX_BOUNDARY_VERTICES} вершин.")
                    } else {
                        "Контуры площадки не удалось замкнуть.".to_owned()
                    }
                })?;
                let contours = std::iter::once(outer)
                    .chain(holes)
                    .map(|ring| {
                        ring.verts
                            .into_iter()
                            .map(|id| originals[id as usize])
                            .collect()
                    })
                    .collect();
                Surface::new(contours, area, z_max)
            });
        let (surface, reason) = match surface {
            Ok(surface) => (Some(surface), "Верхняя горизонтальная площадка.".to_owned()),
            Err(reason) => (None, reason),
        };
        faces.push(Face {
            id: feature.id,
            body,
            area,
            normal: canonical_normal(feature.normal),
            z: f64::from(z_max),
            holes,
            eligible: surface.is_some(),
            reason,
            facets: feature
                .facets
                .iter()
                .map(|&facet| triangle_base + facet as usize)
                .collect(),
            edges: Vec::new(),
            surface,
        });
    }
    assign_edges(&features, &originals, &mut faces[face_base..]);
    triangles.extend(
        corners
            .iter()
            .zip(features.facet_face)
            .map(|(&vertices, face)| LocatedTriangle {
                vertices,
                face: face_base + face as usize,
            }),
    );
    Ok(closed)
}

fn eligible(feature: &Feature, closed: bool, at_top: bool, upward: bool) -> Result<(), String> {
    let [x, y, z] = feature.normal;
    let reason = if x.abs() > 1e-10 || y.abs() > 1e-10 || (z.abs() - 1.0).abs() > 1e-10 {
        "Грань не горизонтальна."
    } else if !at_top {
        "Грань не лежит на общей верхней отметке Z."
    } else if !closed {
        "Оболочка открыта или имеет несогласованные швы."
    } else if !upward {
        "Ориентация треугольников верхней грани не подтверждена."
    } else {
        return Ok(());
    };
    Err(reason.into())
}

fn assign_edges(features: &Features, originals: &[[f32; 3]], faces: &mut [Face]) {
    for edge in &features.edges {
        let mut previous = None;
        for facet in edge.facets.iter().take(edge.n_facets.min(2) as usize) {
            let face = features.facet_face[*facet as usize] as usize;
            if previous != Some(face) {
                faces[face]
                    .edges
                    .extend([originals[edge.a as usize], originals[edge.b as usize]]);
            }
            previous = Some(face);
        }
    }
}

fn weld(vertex: [f32; 3]) -> Key {
    weld_f64(vertex.map(f64::from))
}

fn weld_f64(vertex: [f64; 3]) -> Key {
    vertex.map(|v| (v * SCALE).round() as i64)
}

fn canonical_normal(normal: [f64; 3]) -> [f64; 3] {
    if normal.iter().find(|&&v| v != 0.0).is_some_and(|&v| v < 0.0) {
        normal.map(|v| -v)
    } else {
        normal
    }
}
