//! Durable selection and cutter references over CamCraft's recognized faces and catalogs.
use crate::{
    mill::{Accessories, Setup, StockSpec},
    post::{Axes, Process, Profile},
    strategy::Strategy,
    surfaces::Part,
    tooling::{self, Cut},
};
use camcraft_tools::cutting::WorkMaterial;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MillSetup {
    face: Selection,
    cut: Cutting,
    axes: Axes,
    profile: Profile,
    accessories: Accessories,
    #[serde(default)]
    stock: StockSpec,
    strategy: Strategy,
    #[serde(default = "Setup::default_clearance_mm")]
    clearance_mm: f64,
    build: bool,
}

// Face order is a display choice. Coincident bodies can have identical IDs.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Selection {
    None,
    Face { body: usize, id: u64 },
}

impl MillSetup {
    pub(super) fn capture(part: &Part, setup: Setup) -> Result<Self, String> {
        setup.profile.validate(Process::Mill(setup.axes))?;
        setup.validate_clearance()?;
        setup.stock.validate()?;
        let face = match setup.face {
            None => Selection::None,
            Some(index) => {
                let face = part
                    .faces
                    .get(index)
                    .ok_or("В детали нет выбранной грани.")?;
                Selection::Face {
                    body: face.body,
                    id: face.id,
                }
            }
        };
        Ok(Self {
            face,
            cut: Cutting::capture(setup.cut)?,
            axes: setup.axes,
            profile: setup.profile,
            accessories: setup.accessories,
            stock: setup.stock,
            strategy: setup.strategy,
            clearance_mm: setup.clearance_mm,
            build: setup.build,
        })
    }

    pub(super) fn resolve(self, part: &Part) -> Result<Setup, String> {
        self.stock.validate()?;
        let face = match self.face {
            Selection::None => None,
            Selection::Face { body, id } => Some(unique(
                &part.faces,
                |face| face.body == body && face.id == id,
                "Выбранная грань",
            )?),
        };
        Ok(Setup {
            face,
            cut: self.cut.resolve()?,
            axes: self.axes,
            profile: self.profile,
            accessories: self.accessories,
            stock: self.stock,
            strategy: self.strategy,
            clearance_mm: self.clearance_mm,
            build: self.build,
        })
    }
}

// Never use a saved row index or rerun a preset: order and defaults can
// change, and a familiar catalog name alone does not prove the same geometry.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cutter {
    name: String,
    diameter: f64,
    shank: f64,
    flute: f64,
    flat: bool,
    kind: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Holder {
    name: String,
    gauge: f64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Coolant {
    Dry,
    External,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cutting {
    tool: Cutter,
    holder: Holder,
    material: String,
    coolant: Coolant,
    teeth: u32,
    vc: f64,
    fz: f64,
    ap: f64,
    ae: f64,
    plunge_pct: f64,
    stickout: f64,
}

impl Cutting {
    fn capture(cut: Cut) -> Result<Self, String> {
        tooling::rates(cut)?;
        let tool = tooling::tools()
            .get(cut.tool)
            .ok_or("Инструмент не найден.")?;
        let holder = tooling::holders()
            .get(cut.holder)
            .ok_or("Держатель не найден.")?;
        let material = WorkMaterial::ALL
            .get(cut.material)
            .ok_or("Материал не найден.")?;
        Ok(Self {
            tool: Cutter {
                name: tool.name.clone(),
                diameter: tool.diameter,
                shank: tool.shank,
                flute: tool.flute,
                flat: tool.flat,
                kind: tool.kind.clone(),
            },
            holder: Holder {
                name: holder.name.clone(),
                gauge: holder.gauge,
            },
            material: material.word().into(),
            coolant: match cut.coolant {
                0 => Coolant::Dry,
                1 => Coolant::External,
                _ => return Err("Неизвестный режим СОЖ.".into()),
            },
            teeth: cut.teeth,
            vc: cut.vc,
            fz: cut.fz,
            ap: cut.ap,
            ae: cut.ae,
            plunge_pct: cut.plunge_pct,
            stickout: cut.stickout,
        })
    }

    fn resolve(self) -> Result<Cut, String> {
        let tool = unique(
            tooling::tools(),
            |row| {
                row.name == self.tool.name
                    && row.diameter == self.tool.diameter
                    && row.shank == self.tool.shank
                    && row.flute == self.tool.flute
                    && row.flat == self.tool.flat
                    && row.kind == self.tool.kind
            },
            "Инструмент и его размеры",
        )?;
        let holder = unique(
            tooling::holders(),
            |row| row.name == self.holder.name && row.gauge == self.holder.gauge,
            "Держатель и его длина",
        )?;
        let material = unique(
            &WorkMaterial::ALL,
            |row| row.word() == self.material,
            "Материал заготовки",
        )?;
        Ok(Cut {
            tool,
            holder,
            material,
            coolant: match self.coolant {
                Coolant::Dry => 0,
                Coolant::External => 1,
            },
            teeth: self.teeth,
            vc: self.vc,
            fz: self.fz,
            ap: self.ap,
            ae: self.ae,
            plunge_pct: self.plunge_pct,
            stickout: self.stickout,
        })
    }
}

fn unique<T>(rows: &[T], matches: impl Fn(&T) -> bool, label: &str) -> Result<usize, String> {
    let mut found = rows
        .iter()
        .enumerate()
        .filter_map(|(i, row)| matches(row).then_some(i));
    let index = found
        .next()
        .ok_or_else(|| format!("{label}: нет совпадения с проектом."))?;
    if found.next().is_some() {
        return Err(format!("{label}: неоднозначная ссылка в проекте."));
    }
    Ok(index)
}
