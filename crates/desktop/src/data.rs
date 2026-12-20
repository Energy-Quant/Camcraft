//! Read-only native document loading from CamCraft project and impeller formats.
mod history;
mod project;
use crate::{
    geometry,
    types::{Document, Mesh, Source},
};
use glam::Vec3;
use std::{io::Read, path::Path};

pub(super) fn read(path: &Path, cap: u64) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if file
        .metadata()
        .map_err(|e| format!("{}: не удалось проверить размер: {e}", path.display()))?
        .len()
        > cap
    {
        return Err(format!(
            "{}: превышен допустимый размер файла",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    file.take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > cap {
        return Err(format!(
            "{}: превышен допустимый размер файла",
            path.display()
        ));
    }
    Ok(bytes)
}
pub(super) fn json<T: serde::de::DeserializeOwned>(path: &Path, cap: u64) -> Result<T, String> {
    serde_json::from_slice(&read(path, cap)?).map_err(|e| format!("{}: {e}", path.display()))
}
fn bounds(meshes: &[Mesh]) -> Result<(Vec3, f32), String> {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for p in meshes.iter().flat_map(|m| &m.vertices) {
        let v = Vec3::from_array(*p);
        if !v.is_finite() {
            return Err("Модель содержит неконечные координаты".into());
        }
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if !lo.is_finite() || !hi.is_finite() {
        return Err("Модель не содержит треугольников".into());
    }
    let center = lo * 0.5 + hi * 0.5;
    let radius = meshes
        .iter()
        .flat_map(|m| &m.vertices)
        .map(|p| (Vec3::from_array(*p) - center).length())
        .fold(0.0_f32, f32::max);
    if !radius.is_finite() || radius <= 0.0 {
        return Err("Недопустимые границы модели".into());
    }
    Ok((center, radius))
}
pub fn load(src: &Source) -> Result<Document, String> {
    if src.demo {
        return Ok(crate::surfaces::demo());
    }
    let input = src
        .input
        .as_deref()
        .ok_or("Выберите папку расчёта, posted.json или файл модели")?;
    if input.is_dir() || input.file_name().and_then(|x| x.to_str()) == Some("posted.json") {
        let dir = if input.is_dir() {
            input
        } else {
            input.parent().ok_or("Не найдена папка расчёта")?
        };
        return history::load(dir, src.machine.as_deref());
    }
    let ext = input
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let meshes = match ext.as_str() {
        "camproj" => project::load(input)?,
        "stl" | "step" | "stp" | "obj" => vec![
            geometry::read_model(input).map_err(|e| format!("Не удалось загрузить модель: {e}"))?,
        ],
        _ => {
            return Err(
                "Неподдерживаемый файл; выберите папку расчёта, .camproj, STL, STEP или OBJ".into(),
            );
        }
    };
    let (center, radius) = bounds(&meshes)?;
    Ok(Document {
        name: input
            .file_stem()
            .and_then(|x| x.to_str())
            .unwrap_or("Model")
            .to_owned(),
        history: None,
        meshes,
        center,
        radius,
        has_machine: false,
        notes: vec!["Статическая модель: история материала и движение станка недоступны.".into()],
    })
}
