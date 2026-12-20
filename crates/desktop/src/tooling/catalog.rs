//! Bounded desktop views over the CamCraft cutter and HSK-A63 holder catalogs.
use super::{HolderRow, ToolRow};
use camcraft_tools::{
    holder_library::{self, Clamp, HSK_A63, HolderEntry},
    tools::{self, Tool, ToolKind},
};
use std::sync::LazyLock;

pub(super) struct Tools {
    pub rows: Vec<ToolRow>,
    definitions: Vec<Tool>,
}

pub(super) struct Holders {
    rows: Vec<HolderRow>,
    pub entries: Vec<HolderEntry>,
}

pub(super) static TOOLS: LazyLock<Tools> = LazyLock::new(|| {
    let mut rows = Vec::new();
    let mut definitions = Vec::new();
    for (name, tool) in tools::catalog()
        .into_iter()
        .filter(|(name, tool)| display_kind(name, tool).is_some() && valid_geometry(tool))
        .filter(|(_, tool)| HOLDERS.entries.iter().any(|entry| matching(tool, entry)))
        .take(128)
    {
        if let Some((kind, flat)) = display_kind(name, &tool) {
            rows.push(ToolRow {
                name: name.into(),
                diameter: tool.diameter,
                shank: tool.shank_d,
                flute: tool.flute_len,
                kind: kind.into(),
                flat,
            });
            definitions.push(tool);
        }
    }
    Tools { rows, definitions }
});

pub(super) static HOLDERS: LazyLock<Holders> = LazyLock::new(|| {
    let entries: Vec<_> = holder_library::library()
        .into_iter()
        .filter(|entry| entry.taper == Some(HSK_A63))
        // The tool catalog has no Weldon-flat geometry.
        .filter(|entry| !matches!(entry.clamp, Clamp::Weldon { .. }))
        .filter(|entry| entry.points(0.0, entry.gauge_len).is_ok())
        .take(128)
        .collect();
    let rows = entries
        .iter()
        .map(|entry| HolderRow {
            name: entry.name(),
            gauge: entry.gauge_len,
        })
        .collect();
    Holders { rows, entries }
});

pub fn tools() -> &'static [ToolRow] {
    &TOOLS.rows
}
pub fn holders() -> &'static [HolderRow] {
    &HOLDERS.rows
}
pub fn materials() -> &'static [&'static str] {
    &[
        "Алюминий 6061",
        "Низкоуглеродистая сталь",
        "Нержавеющая сталь 304",
        "Серый чугун",
        "Латунь",
        "Полиацеталь (POM)",
        "Мягкая древесина",
        "Твёрдая древесина",
        "МДФ",
        "Фанера",
        "Акрил (PMMA)",
        "ПНД (HDPE)",
        "Медь C11000",
    ]
}

pub(super) fn definition(index: usize) -> Option<&'static Tool> {
    TOOLS.definitions.get(index)
}

pub(super) fn holder(index: usize) -> Option<&'static HolderEntry> {
    HOLDERS.entries.get(index)
}

pub(super) fn matching(tool: &Tool, holder: &HolderEntry) -> bool {
    holder.fits_shank(tool.shank_d).is_ok()
}

fn display_kind(name: &str, tool: &Tool) -> Option<(&'static str, bool)> {
    match tool.kind {
        // Router compression/downcut and surfacing tools need other profiles.
        ToolKind::EndMill if name.starts_with("EM-") && tool.corner_r == 0.0 => {
            Some(("Плоская фреза", true))
        }
        ToolKind::BallNose => Some(("Сферическая фреза", false)),
        ToolKind::BullNose => Some(("Радиусная фреза", false)),
        ToolKind::Drill => Some(("Спиральное сверло", false)),
        _ => None,
    }
}

fn valid_geometry(tool: &Tool) -> bool {
    let r = tool.diameter * 0.5;
    let nose = match tool.kind {
        ToolKind::BallNose => r,
        ToolKind::BullNose if tool.corner_r > 0.0 && tool.corner_r < r => tool.corner_r,
        ToolKind::BullNose => return false,
        ToolKind::Drill if (90.0..=160.0).contains(&tool.tip_angle) => {
            r / (0.5 * tool.tip_angle.to_radians()).tan()
        }
        ToolKind::Drill => return false,
        _ => 0.0,
    };
    tool.is_sane()
        && tool.shank_len > tool.shank_d
        && tool.flute_len > nose
        && tool.flutes.is_none_or(|n| (1..=8).contains(&n))
        && [tool.diameter, tool.shank_d, tool.flute_len, tool.shank_len]
            .into_iter()
            .all(|n| (0.1..=250.0).contains(&n))
}
