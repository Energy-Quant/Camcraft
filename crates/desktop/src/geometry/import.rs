//! Model import validation, from CamCraft mesh readers and STEP importer.
use crate::types::{Mesh, Node};
use glam::Vec3;
use std::io::Read;
use std::path::Path;

const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Не удалось открыть файл: {e}"))?;
    let mut data = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut data)
        .map_err(|e| format!("Не удалось прочитать файл: {e}"))?;
    if data.len() as u64 > MAX_FILE_BYTES {
        return Err("Файл модели превышает допустимый размер".into());
    }
    Ok(data)
}

pub fn read_model(path: &Path) -> Result<Mesh, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let input = match ext.as_str() {
        "stl" => camcraft_geometry::mesh_read::stl::parse_file(path).map_err(|e| e.to_string())?,
        "obj" => {
            let data = read_limited(path)?;
            camcraft_geometry::mesh_read::obj::parse(&data).map_err(|e| e.to_string())?
        }
        "step" | "stp" => {
            let data = read_limited(path)?;
            let step = camcraft_geometry::step::parse(&data, 2_000_000, 0.05)
                .map_err(|e| e.to_string())?;
            if step.length_units_mm.is_empty()
                || step
                    .length_units_mm
                    .iter()
                    .any(|u| !u.is_finite() || *u <= 0.)
                || step.open.is_some()
            {
                return Err("Недопустимые единицы или неполная геометрия STEP".into());
            }
            step.mesh
        }
        _ => return Err("Неподдерживаемый формат модели".into()),
    };
    if input.facets.is_empty() || input.facets.len() > 2_000_000 {
        return Err("Модель пуста или превышает ограничение числа граней".into());
    }
    let mut vertices = Vec::with_capacity(input.facets.len() * 3);
    for tri in input.facets.iter() {
        let mut points = [Vec3::ZERO; 3];
        for (i, p) in [tri.a, tri.b, tri.c].iter().enumerate() {
            if !p.is_finite() || p.x.abs() > 1e7 || p.y.abs() > 1e7 || p.z.abs() > 1e7 {
                return Err("Недопустимая координата модели".into());
            }
            points[i] = Vec3::new(p.x as f32, p.y as f32, p.z as f32);
        }
        let normal = (points[1] - points[0]).cross(points[2] - points[0]);
        if !normal.is_finite() || normal.length_squared() < 1e-20 {
            return Err("Недопустимый или вырожденный треугольник модели".into());
        }
        vertices.extend(points.map(|point| point.to_array()));
    }
    Ok(Mesh {
        node: Node::Model,
        vertices,
        color: [0.69, 0.74, 0.78],
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknown() {
        assert!(read_model(Path::new("missing.xyz")).is_err());
    }
}
