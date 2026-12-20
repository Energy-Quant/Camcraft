//! Пользовательские технологические режимы. При применении числа копируются
//! в проект, поэтому планировщик и экспорт работают без локальной библиотеки.

mod storage;

pub use storage::{MAX_LIBRARY_BYTES, Store};

use crate::model::{
    Document, Error, Mode, Object, Operation, PresetProvenance, Result, check_name,
    validate_laser_settings, validate_machine_profile,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const LIBRARY_VERSION: u32 = 1;
pub const MAX_PRESETS: usize = 512;
pub const MAX_NOTE_BYTES: usize = 2048;
const LIBRARY_FORMAT: &str = "photon-process-library";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub name: String,
    pub material: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness_mm: Option<f64>,
    pub mode: Mode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine_profile: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub speed_mm_s: f64,
    pub power_pct: f64,
    pub passes: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angle_deg: Option<f64>,
}

impl Recipe {
    pub fn from_operation(op: &Operation, machine_profile: Option<&str>) -> Self {
        Self {
            name: String::new(),
            material: String::new(),
            thickness_mm: None,
            mode: op.mode,
            machine_profile: machine_profile.map(str::to_owned),
            note: String::new(),
            speed_mm_s: op.speed_mm_s,
            power_pct: op.power_pct,
            passes: op.passes,
            spacing_mm: uses_spacing(op.mode).then_some(op.spacing_mm),
            angle_deg: (op.mode == Mode::Fill).then_some(op.angle_deg),
        }
    }

    pub fn validate(&self) -> Result<()> {
        for (value, label) in [
            (&self.name, "название режима"),
            (&self.material, "материал"),
        ] {
            check_name(value)?;
            if value.trim().is_empty() {
                return Err(Error::Format(format!("укажите {label}")));
            }
        }
        validate_machine_profile(self.machine_profile.as_deref())?;
        if self.note.len() > MAX_NOTE_BYTES {
            return Err(Error::Limit("заметки (2048 байт)"));
        }
        if self
            .note
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
        {
            return Err(Error::Format("управляющие символы в заметке".into()));
        }
        if let Some(thickness) = self.thickness_mm {
            positive(thickness, "толщина, мм")?;
        }
        validate_laser_settings(self.speed_mm_s, self.power_pct, self.passes)?;
        match (uses_spacing(self.mode), self.spacing_mm) {
            (true, Some(spacing)) => positive(spacing, "шаг, мм")?,
            (false, None) => {}
            _ => {
                return Err(Error::Format(
                    "шаг в мм обязателен для штриховки и растра".into(),
                ));
            }
        }
        match (self.mode, self.angle_deg) {
            (Mode::Fill, Some(angle)) if angle.is_finite() => {}
            (Mode::Fill, Some(_)) => return Err(Error::NonFinite("угол, °")),
            (Mode::Cut | Mode::Engrave | Mode::Raster, None) => {}
            _ => {
                return Err(Error::Format(
                    "угол в градусах задаётся только для штриховки".into(),
                ));
            }
        }
        Ok(())
    }
}

fn positive(value: f64, field: &'static str) -> Result<()> {
    if !value.is_finite() {
        return Err(Error::NonFinite(field));
    }
    if value <= 0.0 {
        return Err(Error::OutOfRange(field));
    }
    Ok(())
}

pub fn uses_spacing(mode: Mode) -> bool {
    matches!(mode, Mode::Fill | Mode::Raster)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    pub id: String,
    pub revision: u32,
    pub recipe: Recipe,
}

impl Preset {
    pub fn provenance(&self) -> PresetProvenance {
        PresetProvenance {
            id: self.id.clone(),
            revision: self.revision,
        }
    }

    fn validate(&self) -> Result<()> {
        self.provenance().validate()?;
        self.recipe.validate()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Library {
    presets: Vec<Preset>,
}

impl Default for Library {
    fn default() -> Self {
        Self::empty()
    }
}

impl Library {
    pub fn empty() -> Self {
        Self {
            presets: Vec::new(),
        }
    }

    pub fn entries(&self) -> &[Preset] {
        &self.presets
    }

    pub fn get(&self, id: &str) -> Option<&Preset> {
        self.presets.iter().find(|entry| entry.id == id)
    }

    pub fn create(&mut self, recipe: Recipe) -> Result<Preset> {
        if self.presets.len() >= MAX_PRESETS {
            return Err(Error::Limit("режимов в библиотеке"));
        }
        recipe.validate()?;
        let mut random = [0; 16];
        getrandom::fill(&mut random)
            .map_err(|error| Error::Io(format!("создание идентификатора режима: {error}")))?;
        let id = URL_SAFE_NO_PAD.encode(random);
        if self.get(&id).is_some() {
            return Err(Error::Format(
                "совпадение идентификаторов режима, повторите создание".into(),
            ));
        }
        let entry = Preset {
            id,
            revision: 1,
            recipe,
        };
        self.presets.push(entry.clone());
        Ok(entry)
    }

    fn checked_index(&self, expected: &Preset) -> Result<usize> {
        self.presets
            .iter()
            .position(|entry| entry == expected)
            .ok_or_else(|| {
                Error::Format("запись изменилась или удалена, обновите библиотеку".into())
            })
    }

    pub fn edit(&mut self, expected: &Preset, recipe: Recipe) -> Result<Preset> {
        recipe.validate()?;
        let index = self.checked_index(expected)?;
        let entry = &mut self.presets[index];
        if entry.recipe != recipe {
            entry.revision = entry
                .revision
                .checked_add(1)
                .ok_or(Error::Limit("ревизии режима"))?;
            entry.recipe = recipe;
        }
        Ok(entry.clone())
    }

    pub fn remove(&mut self, expected: &Preset) -> Result<()> {
        let index = self.checked_index(expected)?;
        self.presets.remove(index);
        Ok(())
    }

    /// Совпадающие записи пропускаются. Любое расхождение под тем же ID
    /// отклоняет весь импорт, даже если одна ревизия новее другой.
    pub fn merge(&mut self, incoming: &Library) -> Result<usize> {
        let by_id: HashMap<_, _> = self.presets.iter().map(|p| (p.id.as_str(), p)).collect();
        let mut added = Vec::new();
        for entry in &incoming.presets {
            match by_id.get(entry.id.as_str()) {
                None => added.push(entry.clone()),
                Some(current) if *current == entry => {}
                Some(current) => {
                    return Err(Error::Format(format!(
                        "конфликт режима «{}» ({}): локальная ревизия {}, импортируемая {}",
                        current.recipe.name, current.id, current.revision, entry.revision,
                    )));
                }
            }
        }
        if self.presets.len() + added.len() > MAX_PRESETS {
            return Err(Error::Limit("режимов в библиотеке"));
        }
        let count = added.len();
        self.presets.extend(added);
        Ok(count)
    }

    fn validate(&self) -> Result<()> {
        if self.presets.len() > MAX_PRESETS {
            return Err(Error::Limit("режимов в библиотеке"));
        }
        let mut ids = HashSet::new();
        for entry in &self.presets {
            entry.validate()?;
            if !ids.insert(&entry.id) {
                return Err(Error::Format(format!(
                    "повтор идентификатора режима {}",
                    entry.id
                )));
            }
        }
        Ok(())
    }
}

/// При выборе объекта без явной операции подходит ровно одна назначенная операция.
pub fn selected_operation(
    doc: &Document,
    selected: Option<u64>,
    operation: Option<u64>,
) -> Option<&Operation> {
    if let Some(id) = operation {
        return doc.operations.iter().find(|op| op.id == id);
    }
    let id = selected?;
    let mut candidates = doc.operations.iter().filter(|op| op.object_id == id);
    let first = candidates.next()?;
    candidates.next().is_none().then_some(first)
}

#[derive(Clone, Debug)]
pub struct Application {
    pub(crate) object: Object,
    pub(crate) machine_profile: Option<String>,
    pub(crate) machine_target: Option<String>,
    pub(crate) bed_mm: [f64; 2],
    pub(crate) s_max: u32,
    pub(crate) before: Operation,
    pub(crate) after: Operation,
}

impl Application {
    pub fn preview(doc: &Document, operation_id: u64, preset: &Preset) -> Result<Self> {
        preset.validate()?;
        let op = doc
            .operations
            .iter()
            .find(|op| op.id == operation_id)
            .ok_or(Error::BadId(operation_id))?;
        let recipe = &preset.recipe;
        if op.mode != recipe.mode {
            return Err(Error::Format(format!(
                "тип режима «{}» отличается от типа операции «{}»",
                recipe.mode.ru(),
                op.mode.ru(),
            )));
        }
        if let Some(profile) = &recipe.machine_profile
            && doc.machine_profile.as_ref() != Some(profile)
        {
            return Err(Error::Format(format!(
                "режиму нужен профиль «{}», профиль проекта — {}",
                profile,
                doc.machine_profile.as_deref().unwrap_or("не задан"),
            )));
        }
        let object = doc.object(op.object_id).ok_or(Error::DanglingRef {
            op: op.id,
            obj: op.object_id,
        })?;
        let mut after = op.clone();
        after.speed_mm_s = recipe.speed_mm_s;
        after.power_pct = recipe.power_pct;
        after.passes = recipe.passes;
        if let Some(spacing) = recipe.spacing_mm {
            after.spacing_mm = spacing;
        }
        if let Some(angle) = recipe.angle_deg {
            after.angle_deg = angle;
        }
        after.preset_provenance = Some(preset.provenance());
        Ok(Self {
            object: object.clone(),
            machine_profile: doc.machine_profile.clone(),
            machine_target: doc.machine_target.clone(),
            bed_mm: doc.bed_mm,
            s_max: doc.s_max,
            before: op.clone(),
            after,
        })
    }

    pub fn object(&self) -> &Object {
        &self.object
    }

    pub fn before(&self) -> &Operation {
        &self.before
    }

    pub fn after(&self) -> &Operation {
        &self.after
    }
}
