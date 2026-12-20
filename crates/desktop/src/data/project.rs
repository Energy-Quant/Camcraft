//! Read embedded model triangles from CamCraft v59 project serialization.
use crate::types::{Mesh, Node};
use glam::{Quat, Vec3};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Project {
    version: u32,
    entities: Vec<Entity>,
}
#[derive(Deserialize)]
struct Entity {
    kind: Option<String>,
    facets: Option<Vec<[[f32; 3]; 3]>>,
    translation: [f32; 3],
    rotation: [f32; 4],
    model_group: Option<serde_json::Value>,
    geometry: Option<serde_json::Value>,
    parent: Option<serde_json::Value>,
    children: Option<serde_json::Value>,
}
fn parse(project: Project) -> Result<Vec<Mesh>, String> {
    if project.version != 59 {
        return Err("Поддерживается только версия 59 файла .camproj".into());
    }
    let mut meshes = Vec::new();
    let mut face_count = 0usize;
    for e in project.entities {
        if e.model_group.is_some()
            || e.geometry.is_some()
            || e.parent.is_some()
            || e.children.is_some()
        {
            return Err("Иерархия проекта или общая геометрия не поддерживается".into());
        }
        match e.kind.as_deref() {
            None | Some("model") => {}
            Some("stock" | "tool" | "operation") => continue,
            Some(_) => return Err("Неподдерживаемый тип объекта проекта".into()),
        }
        let facets = e
            .facets
            .ok_or("Модель проекта не содержит встроенных треугольников")?;
        face_count = face_count
            .checked_add(facets.len())
            .ok_or("Слишком много граней")?;
        if face_count > 2_000_000 {
            return Err("Слишком много граней модели (более 2 млн)".into());
        }
        if facets.is_empty() {
            return Err("Модель проекта не содержит встроенных треугольников".into());
        }
        let q = Quat::from_array(e.rotation);
        let t = Vec3::from_array(e.translation);
        let len = q.length_squared();
        if !q.is_finite() || !t.is_finite() || !len.is_finite() || (len - 1.0).abs() > 0.001 {
            return Err("Недопустимое преобразование модели".into());
        }
        let mut vertices = Vec::new();
        for triangle in facets {
            let mut transformed = [Vec3::ZERO; 3];
            for (i, p) in triangle.into_iter().enumerate() {
                let p = Vec3::from_array(p);
                let v = q * p + t;
                if !p.is_finite() || !v.is_finite() {
                    return Err("Недопустимая вершина модели".into());
                }
                transformed[i] = v;
            }
            let cross = (transformed[1] - transformed[0]).cross(transformed[2] - transformed[0]);
            if !cross.is_finite()
                || cross.length_squared() == 0.0
                || !cross.length_squared().is_finite()
            {
                return Err("Вырожденный треугольник модели".into());
            }
            vertices.extend(transformed.into_iter().map(|v| v.to_array()));
        }
        meshes.push(Mesh {
            node: Node::Model,
            vertices,
            color: [0.7, 0.72, 0.75],
        });
    }
    if meshes.is_empty() {
        return Err("В проекте нет встроенного тела модели".into());
    }
    Ok(meshes)
}
pub(super) fn load(path: &Path) -> Result<Vec<Mesh>, String> {
    parse(super::json(path, 256_000_000)?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transformed_triangle_and_collapsed_triangle() {
        let p: Project = serde_json::from_str(r#"{"version":59,"entities":[{"translation":[2,3,4],"rotation":[0,0,0.70710678,0.70710678],"facets":[[[0,0,0],[1,0,0],[0,1,0]]]}]}"#).unwrap();
        let mesh = parse(p).unwrap();
        let v = &mesh[0].vertices;
        assert!((v[1][0] - 2.0).abs() < 0.00001 && (v[1][1] - 4.0).abs() < 0.00001);
        assert!((v[2][0] - 1.0).abs() < 0.00001 && (v[2][2] - 4.0).abs() < 0.00001);
        let p: Project = serde_json::from_str(r#"{"version":59,"entities":[{"translation":[0,0,0],"rotation":[0,0,0,1],"facets":[[[100000000,0,0],[100000001,0,0],[100000000,1,0]]]}]}"#).unwrap();
        assert!(parse(p).is_err());
        let p: Project = serde_json::from_str(r#"{"version":59,"entities":[{"kind":"sketch","translation":[0,0,0],"rotation":[0,0,0,1]}]}"#).unwrap();
        assert!(parse(p).is_err());
    }
    #[test]
    fn rejects_missing_or_invalid_body() {
        let p: Project = serde_json::from_str(
            r#"{"version":59,"entities":[{"translation":[0,0,0],"rotation":[0,0,0,1]}]}"#,
        )
        .unwrap();
        assert!(parse(p).is_err());
        let p: Project = serde_json::from_str(r#"{"version":59,"entities":[{"translation":[0,0,0],"rotation":[0,0,0,0],"facets":[[[0,0,0],[1,0,0],[0,1,0]]]}]}"#).unwrap();
        assert!(parse(p).is_err());
    }
}
