//! Read and validate discrete material history from the public impeller example format.
use super::json;
use crate::{
    geometry,
    types::{Document, Frame, History, Label},
};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Report {
    dims: [u32; 3],
    low: [f32; 3],
    pitch: f32,
    radius: f32,
    flute: f32,
    removed: Vec<u64>,
    gouge: Vec<u64>,
    stock: u64,
    rest: u64,
}
fn field(bytes: &[u8], r: &Report, frames: usize) -> Result<Vec<u32>, String> {
    let n = r
        .dims
        .iter()
        .try_fold(1usize, |n, &d| {
            if d == 0 {
                None
            } else {
                n.checked_mul(d as usize)
            }
        })
        .ok_or("Недопустимые размеры сетки")?;
    if n > 100_000_000 || n.checked_mul(3) != Some(bytes.len()) {
        return Err("Неверная длина файла поля или размер сетки".into());
    }
    if !(2..65535).contains(&frames) || r.removed.len() != frames || r.gouge.len() != frames {
        return Err("Число кадров не совпадает с отчётом".into());
    }
    let mut removed = vec![0u64; frames];
    let mut gouge = vec![0u64; frames];
    let mut stock = 0u64;
    let mut rest = 0u64;
    let mut cells = Vec::with_capacity(n);
    for i in 0..n {
        let t = u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]) as usize;
        let nominal = bytes[2 * n + i];
        if nominal > 1 {
            return Err("Недопустимый признак номинальной модели".into());
        }
        if t == 0 {
            if nominal != 0 {
                return Err("Ячейка модели вне заготовки".into());
            }
        } else {
            stock += 1;
            if t == 65535 {
                if nominal == 0 {
                    rest += 1;
                }
            } else {
                if t >= frames {
                    return Err("Индекс кадра удаления вне диапазона".into());
                }
                removed[t] += 1;
                gouge[t] += u64::from(nominal);
            }
        }
        cells.push(t as u32 | ((nominal as u32) << 16));
    }
    if stock != r.stock || rest != r.rest || removed != r.removed || gouge != r.gouge {
        return Err("Данные поля не соответствуют отчёту".into());
    }
    Ok(cells)
}
fn extra(
    sum_removed: u64,
    cumulative: u64,
    sum_gouge: u64,
    cumulative_gouge: u64,
    rest: u64,
    volume: f64,
) -> f64 {
    ((sum_removed - cumulative) - (sum_gouge - cumulative_gouge) + rest) as f64 * volume
}
pub(super) fn load(dir: &Path, machine: Option<&Path>) -> Result<Document, String> {
    let poses: Vec<[f32; 5]> = json(&dir.join("posted.json"), 32_000_000)?;
    let labels: Vec<(String, i32, String)> = json(&dir.join("labels.json"), 32_000_000)?;
    let grid = dir.join("grid-0.5");
    let r: Report = json(&grid.join("report.json"), 32_000_000)?;
    if r.dims != [360, 360, 132]
        || r.low != [-90.0, -90.0, 14.0]
        || r.pitch != 0.5
        || r.radius != 3.0
        || r.flute != 22.0
        || r.dims
            .iter()
            .enumerate()
            .any(|(i, d)| !(r.low[i] + *d as f32 * r.pitch).is_finite())
    {
        return Err("Неверная или неподдерживаемая сетка либо инструмент".into());
    }
    if !(2..65535).contains(&poses.len())
        || poses.len() != labels.len()
        || poses.iter().any(|p| {
            p.iter().any(|v| !v.is_finite() || v.abs() >= 1000.0)
                || p[3].abs() > 45.0
                || p[2] < 14.0
        })
        || poses.first().is_none_or(|p| p[2] < 90.0)
        || poses.last().is_none_or(|p| p[2] < 90.0)
        || labels.iter().any(|(s, b, m)| {
            !matches!(s.as_str(), "face" | "rough" | "plus" | "minus")
                || !(-1..=8).contains(b)
                || !matches!(m.as_str(), "link" | "cut" | "lift")
        })
    {
        return Err("Неверные координаты или метки кадров".into());
    }
    let bytes = super::read(&grid.join("field.bin"), 360 * 360 * 132 * 3)?;
    let cells = field(&bytes, &r, poses.len())?;
    let sum_removed: u64 = r.removed.iter().sum();
    let sum_gouge: u64 = r.gouge.iter().sum();
    let mut cumulative = 0u64;
    let mut cumulative_gouge = 0u64;
    let volume = f64::from(r.pitch).powi(3) / 1000.0;
    let frames = poses
        .into_iter()
        .enumerate()
        .map(|(i, pose)| {
            cumulative += r.removed[i];
            cumulative_gouge += r.gouge[i];
            Frame {
                pose,
                removed: cumulative as f64 * volume,
                gouge: cumulative_gouge as f64 * volume,
                extra: extra(
                    sum_removed,
                    cumulative,
                    sum_gouge,
                    cumulative_gouge,
                    r.rest,
                    volume,
                ),
            }
        })
        .collect();
    let labels = labels
        .into_iter()
        .map(|(stage, blade, motion)| Label {
            stage,
            blade,
            motion,
        })
        .collect();
    Ok(Document {
        name: "Крыльчатка · Ø180".into(),
        center: glam::Vec3::new(0.0, 0.0, 47.0),
        radius: 96.0,
        meshes: geometry::machine(machine).map_err(|e| format!("Не удалось загрузить станок: {e}"))?,
        has_machine: machine.is_some(),
        history: Some(History {
            frames,
            labels,
            cells,
            dims: r.dims,
            low: r.low,
            pitch: r.pitch,
            radius: r.radius,
            flute: r.flute,
        }),
        notes: vec![
            "Дискретный предварительный просмотр; столкновения и безопасность обработки не проверены."
                .into(),
        ],
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn report() -> Report {
        Report {
            dims: [3, 1, 1],
            low: [0.; 3],
            pitch: 0.5,
            radius: 3.,
            flute: 22.,
            removed: vec![0, 1],
            gouge: vec![0, 1],
            stock: 2,
            rest: 1,
        }
    }
    #[test]
    fn early_gouge_does_not_underflow_final_extra() {
        let mut r = report();
        r.dims = [1, 1, 1];
        r.stock = 1;
        r.rest = 0;
        assert!(field(&[1, 0, 1], &r, 2).is_ok());
        assert_eq!(extra(1, 1, 1, 1, 0, 0.000125), 0.0);
    }
    #[test]
    fn field_checks_counts_and_membership() {
        let b = [0, 0, 1, 0, 255, 255, 0, 1, 0];
        assert!(field(&b, &report(), 2).is_ok());
        let mut bad = b;
        bad[7] = 2;
        assert!(field(&bad, &report(), 2).is_err());
        assert!(field(&b[..8], &report(), 2).is_err());
        let mut r = report();
        r.gouge[1] = 0;
        assert!(field(&b, &r, 2).is_err());
    }
}
