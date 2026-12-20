//! Draft tooling for the desktop, using CamCraft's built-in catalog and handbook tables.
use crate::types::Mesh;
use camcraft_tools::cutting::{
    SPINDLE_EFFICIENCY, ToolMaterial, WorkMaterial, feed_for, kc, mean_chip, power_kw, rpm_for,
};
use camcraft_tools::{drill_data, holder_library::Clamp, tools::ToolKind};

mod catalog;
mod mesh;
#[cfg(test)]
mod tests;

use catalog::{HOLDERS, TOOLS, definition, holder, matching};
pub use catalog::{holders, materials, tools};

const MAX_RPM: f64 = 20_000.0;
const MAX_STACK: f64 = 250.0;
const MAX_FEED: f64 = 30_000.0;
const MIN_FEED: f64 = 0.1;
const DEFAULT_TOOL: &str = "EM-0800-4FL";
const COOLANTS: &[&str] = &["Без СОЖ", "Наружная СОЖ"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub tool: usize,
    pub holder: usize,
    pub material: usize,
    pub coolant: usize,
    pub teeth: u32,
    pub vc: f64,
    pub fz: f64,
    pub ap: f64,
    pub ae: f64,
    pub plunge_pct: f64,
    pub stickout: f64,
}

pub struct ToolRow {
    pub name: String,
    pub diameter: f64,
    pub shank: f64,
    pub flute: f64,
    pub kind: String,
    pub flat: bool,
}

pub struct HolderRow {
    pub name: String,
    pub gauge: f64,
}

pub struct Rates {
    pub rpm: f64,
    pub feed: f64,
    pub plunge: f64,
    pub total_length: f64,
    pub warnings: Vec<String>,
    pub load: Option<Load>,
}

pub struct Load {
    pub cm3_min: f64,
    pub drive_kw: f64,
    pub torque_nm: f64,
}

pub fn coolants() -> &'static [&'static str] {
    COOLANTS
}

/// Catalog dimensional compatibility. Actual clamping and balance require verification.
pub fn fits(tool: usize, holder_index: usize) -> bool {
    definition(tool)
        .zip(holder(holder_index))
        .is_some_and(|(tool, holder)| matching(tool, holder))
}

pub fn preset(tool: usize, material: usize) -> Result<Cut, String> {
    let cutter = definition(tool).ok_or("Инструмент отсутствует в каталоге.")?;
    let work = work_material(material)?;
    let holder = HOLDERS
        .entries
        .iter()
        .position(|entry| matching(cutter, entry))
        .ok_or("Нет совместимого держателя HSK-A63.")?;
    let edge = cutter.tool_material.unwrap_or(ToolMaterial::Hss);
    let teeth = cutter.flutes.unwrap_or(2);
    let diameter = cutter.diameter;
    let window = work.window(edge);
    let (vc, fz) = if cutter.kind == ToolKind::Drill {
        let vc = drill_data::vc_window(work, edge).0;
        let fz = drill_data::feed_per_rev(work, edge, diameter)
            .ok_or("Неверный диаметр сверла.")?
            / f64::from(teeth);
        (vc, fz)
    } else {
        (window.vc.0, window.fz10.0 * work.chip_scale(diameter))
    };
    let cut = Cut {
        tool,
        holder,
        material,
        coolant: 0,
        teeth,
        vc: vc.min(0.98 * MAX_RPM * std::f64::consts::PI * diameter / 1000.0),
        fz,
        ap: (0.10 * diameter).min(0.25 * cutter.flute_len),
        ae: 0.35 * diameter,
        plunge_pct: if cutter.kind == ToolKind::Drill {
            100.0
        } else {
            25.0
        },
        stickout: cutter.flute_len
            + (0.25 * cutter.shank_d).min(0.5 * (cutter.shank_len - cutter.shank_d)),
    };
    validate(cut)?;
    Ok(cut)
}

impl Default for Cut {
    fn default() -> Self {
        // An unavailable catalog produces an invalid selection that rates
        // can report without inventing a tool or a holder.
        TOOLS
            .rows
            .iter()
            .position(|row| row.name == DEFAULT_TOOL)
            .or_else(|| TOOLS.rows.iter().position(|row| row.flat))
            .and_then(|tool| preset(tool, 0).ok())
            .unwrap_or(Self {
                tool: usize::MAX,
                holder: usize::MAX,
                material: 0,
                coolant: 0,
                teeth: 4,
                vc: 250.0,
                fz: 0.0375,
                ap: 0.8,
                ae: 2.8,
                plunge_pct: 25.0,
                stickout: 22.5,
            })
    }
}

fn work_material(index: usize) -> Result<WorkMaterial, String> {
    WorkMaterial::ALL
        .get(index)
        .copied()
        .ok_or_else(|| "Выберите материал заготовки.".into())
}

struct Validated {
    tool: &'static camcraft_tools::tools::Tool,
    holder: &'static camcraft_tools::holder_library::HolderEntry,
    rpm: f64,
    feed: f64,
    plunge: f64,
    total_length: f64,
}

fn validate(cut: Cut) -> Result<Validated, String> {
    let tool = definition(cut.tool).ok_or("Выберите инструмент из каталога.")?;
    let holder = holder(cut.holder).ok_or("Выберите держатель из каталога.")?;
    work_material(cut.material)?;
    if cut.coolant >= COOLANTS.len() {
        return Err(
            "Доступны сухая обработка и наружная СОЖ. Внутренняя подача не подтверждена.".into(),
        );
    }
    if !matching(tool, holder) {
        return Err("Держатель несовместим с диаметром хвостовика.".into());
    }
    if !(1..=32).contains(&cut.teeth) {
        return Err("Число зубьев должно быть от 1 до 32.".into());
    }
    if !positive_through(cut.ap, tool.flute_len) {
        return Err("Глубина ap должна быть положительной и не превышать длину канавок.".into());
    }
    if !positive_through(cut.ae, tool.diameter) {
        return Err(
            "Ширина ae должна быть положительной и не превышать диаметр инструмента.".into(),
        );
    }
    // Reserve one shank diameter of straight engagement for the draft.
    // Product-specific minima and bore depths are absent in the library.
    let max_projection = tool.flute_len + tool.shank_len - tool.shank_d;
    if !(tool.flute_len..=max_projection).contains(&cut.stickout) {
        return Err(format!(
            "Вылет должен быть от {:.2} до {max_projection:.2} мм, с запасом хвостовика под зажим.",
            tool.flute_len
        ));
    }
    if !positive_through(cut.plunge_pct, 100.0) {
        return Err("Подача врезания должна быть больше 0 и не выше 100 %.".into());
    }
    let total_length = cut.stickout + holder.gauge_len;
    if !positive_through(total_length, MAX_STACK) {
        return Err("Длина сборки от вершины до базы превышает 250 мм.".into());
    }
    let rpm = rpm_for(cut.vc, tool.diameter);
    if !positive_through(rpm, MAX_RPM) {
        return Err("Частота вращения должна быть больше 0 и не выше 20 000 об/мин.".into());
    }
    if !positive_through(cut.fz, tool.diameter) {
        return Err(
            "Подача на зуб должна быть положительной и не превышать диаметр инструмента.".into(),
        );
    }
    let feed = feed_for(cut.fz, cut.teeth, rpm);
    let plunge = feed * (cut.plunge_pct / 100.0);
    if !(MIN_FEED..=MAX_FEED).contains(&feed) || !(MIN_FEED..=MAX_FEED).contains(&plunge) {
        return Err("Рабочая подача и подача врезания должны быть от 0,1 до 30 000 мм/мин.".into());
    }

    Ok(Validated {
        tool,
        holder,
        rpm,
        feed,
        plunge,
        total_length,
    })
}

fn positive_through(value: f64, maximum: f64) -> bool {
    value > 0.0 && value <= maximum
}

pub fn rates(cut: Cut) -> Result<Rates, String> {
    let v = validate(cut)?;
    let mut warnings = vec![
        "Черновые режимы. Проверьте инструмент, зажим, балансировку и ограничения станка.".into(),
        "Проверьте фактическую глубину посадки и минимальную длину зажима по паспорту держателя."
            .into(),
    ];
    if matches!(v.holder.clamp, Clamp::Er(_)) {
        warnings
            .push("Для держателя ER подберите цангу под фактический диаметр хвостовика.".into());
    }
    if v.tool.tool_material.is_none() {
        warnings.push("Материал сверла и число кромок уточните по маркировке. В шаблоне приняты быстрорежущая сталь и две кромки.".into());
    } else if v.tool.flutes != Some(cut.teeth) {
        warnings.push("Число зубьев для расчёта подачи отличается от каталога инструмента.".into());
    }
    if v.tool.catalog.helix_deg.is_none() {
        warnings.push("Канавки показаны условно. Угол спирали отсутствует в каталоге.".into());
    }
    let load = if v.tool.kind == ToolKind::EndMill && v.tool.corner_r == 0.0 {
        let material = work_material(cut.material)?;
        let window = material.window(v.tool.tool_material.unwrap_or(ToolMaterial::Hss));
        let scale = material.chip_scale(v.tool.diameter);
        if !(window.vc.0..=window.vc.1).contains(&cut.vc)
            || !(window.fz10.0 * scale..=window.fz10.1 * scale).contains(&cut.fz)
        {
            warnings.push(
                "Vc или fz вне справочного диапазона для выбранного материала и фрезы.".into(),
            );
        }
        let hm = mean_chip(cut.fz, cut.ae / v.tool.diameter)
            .ok_or("Нельзя оценить толщину стружки для этого шага.")?;
        let cm3_min = cut.ae * cut.ap * v.feed / 1000.;
        let drive_kw = power_kw(cut.ae, cut.ap, v.feed, kc(material.row(), hm));
        // Use cutting power, not drive input power, for torque at the tool.
        let torque_nm = 60_000. * drive_kw * SPINDLE_EFFICIENCY / (std::f64::consts::TAU * v.rpm);
        if [cm3_min, drive_kw, torque_nm]
            .iter()
            .any(|&x| !x.is_finite() || x <= 0.)
        {
            return Err("Нагрузка вне диапазона расчёта.".into());
        }
        if drive_kw > 20.0 {
            warnings
                .push("Оценка выше каталожных 20 кВт. Проверьте характеристику привода.".into());
        }
        Some(Load {
            cm3_min,
            drive_kw,
            torque_nm,
        })
    } else {
        None
    };
    Ok(Rates {
        rpm: v.rpm,
        feed: v.feed,
        plunge: v.plunge,
        total_length: v.total_length,
        warnings,
        load,
    })
}

pub fn assembly(cut: Cut) -> Result<Vec<Mesh>, String> {
    let v = validate(cut)?;
    mesh::assembly(v.tool, v.holder, cut.stickout)
}

/// Holder cylinder in millimetres from the tool tip, including the nominal gauge length.
pub(crate) fn holder_envelope(cut: Cut) -> Result<(f64, f64, f64), String> {
    let v = validate(cut)?;
    let points = v
        .holder
        .points(cut.stickout, v.holder.gauge_len)
        .map_err(|_| "Не удалось получить профиль держателя из каталога.")?;
    if points.len() < 2 {
        return Err("Недостаточно точек профиля держателя.".into());
    }
    let mut min_z = cut.stickout;
    let mut max_z = v.total_length;
    let mut radius = 0.0_f64;
    for point in points {
        if !point.z.is_finite() || !point.r.is_finite() || point.arc != 0. || point.r < 0. {
            return Err("Некорректная точка профиля держателя.".into());
        }
        min_z = min_z.min(point.z);
        max_z = max_z.max(point.z);
        radius = radius.max(point.r);
    }
    if !min_z.is_finite() || !max_z.is_finite() || min_z >= max_z || radius <= 0. {
        return Err("Не определены габариты держателя.".into());
    }
    Ok((min_z, max_z, radius))
}
