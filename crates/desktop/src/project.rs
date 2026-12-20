//! Self-contained .ccjob drafts from the CamCraft Studio workbench contract.
mod setup;
#[cfg(test)]
mod tests;

use crate::{
    mill,
    surfaces::{self, Facet, Part},
    turn,
    types::{Document, Mesh, Node},
};
use glam::Vec3;
use photon_cam::io;
use serde::{Deserialize, Serialize};
use setup::MillSetup;
use std::{path::Path, sync::Arc};

const VERSION: u32 = 1;
// Compact JSON for 20,000 triangles (180,000 f32 coordinates) plus the recipe.
const MAX_BYTES: usize = 4 << 20;

pub enum Opened {
    Mill(Document, mill::Job),
    Turn(String, turn::Job),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    name: String,
    process: Process,
}

// External tagging requires exactly one process and lets serde stream its
// embedded geometry directly into typed arrays. All model coordinates are mm.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Process {
    Mill {
        setup: MillSetup,
        bodies: Vec<Body>,
    },
    MillChain {
        operations: Vec<SavedOperation>,
        active_id: u32,
        next_id: u32,
        bodies: Vec<Body>,
    },
    Turn {
        setup: turn::Setup,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedOperation {
    id: u32,
    setup: MillSetup,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Body {
    triangles: Vec<Facet>,
}

fn check_name(name: &str) -> Result<(), String> {
    if name.len() > 512
        || name.trim().is_empty()
        || name.chars().any(char::is_control)
        || name.contains(['/', '\\', '\u{2028}', '\u{2029}'])
    {
        return Err("Нужно непустое имя проекта в одну строку без пути, до 512 байт.".into());
    }
    Ok(())
}

fn check_path(path: &Path) -> Result<(), String> {
    if !crate::is_project(path) {
        return Err("Для проекта фрезерования или точения нужен файл .ccjob.".into());
    }
    Ok(())
}

fn encode(name: &str, process: Process) -> Result<Vec<u8>, String> {
    check_name(name)?;
    let version = if matches!(&process, Process::MillChain { .. }) {
        2
    } else {
        VERSION
    };
    let file = File {
        version,
        name: name.to_owned(),
        process,
    };
    let bytes = serde_json::to_vec(&file)
        .map_err(|err| format!("Не удалось записать параметры проекта: {err}"))?;
    if bytes.len() > MAX_BYTES {
        return Err("Проект превышает допустимые 4 МиБ.".into());
    }
    Ok(bytes)
}

fn bodies(part: &Part) -> Result<Vec<Body>, String> {
    Ok(part
        .mesh_bodies()?
        .into_iter()
        .map(|triangles| Body { triangles })
        .collect())
}

pub fn mill(name: &str, part: &Part, setup: mill::Setup) -> Result<Vec<u8>, String> {
    let setup = MillSetup::capture(part, setup)?;
    let bodies = bodies(part)?;
    encode(name, Process::Mill { setup, bodies })
}

pub fn mill_plan(name: &str, part: &Part, plan: &mill::Plan) -> Result<Vec<u8>, String> {
    let Some(first) = plan.operations.first() else {
        return Err("В цепочке должна быть хотя бы одна операция.".into());
    };
    if plan == &mill::Plan::single(first.setup) {
        return mill(name, part, first.setup);
    }
    plan.validate()?;
    let mut operations = Vec::with_capacity(plan.operations.len());
    for operation in &plan.operations {
        operations.push(SavedOperation {
            id: operation.id,
            setup: MillSetup::capture(part, operation.setup)?,
        });
    }
    let active_id = plan
        .operations
        .get(plan.active)
        .map(|operation| operation.id)
        .ok_or("Активная операция отсутствует в цепочке.")?;
    encode(
        name,
        Process::MillChain {
            operations,
            active_id,
            next_id: plan.next_id,
            bodies: bodies(part)?,
        },
    )
}

pub fn turn(name: &str, setup: turn::Setup) -> Result<Vec<u8>, String> {
    turn::Job::new(setup)?;
    encode(name, Process::Turn { setup })
}

pub fn save(path: &Path, data: &[u8]) -> Result<(), String> {
    check_path(path)?;
    // Verify the exact bytes before creating a file, including references and
    // whether a requested build can still be reproduced on the embedded part.
    decode(data)?;
    io::atomic_write_noclobber(path, data).map_err(|err| err.to_string())
}

pub fn open(path: &Path) -> Result<Opened, String> {
    check_path(path)?;
    let data = io::read_bounded(path, MAX_BYTES).map_err(|err| err.to_string())?;
    decode(&data)
}

fn decode(data: &[u8]) -> Result<Opened, String> {
    if data.len() > MAX_BYTES {
        return Err("Проект превышает допустимые 4 МиБ.".into());
    }
    let file: File = serde_json::from_slice(data).map_err(|err| {
        format!(
            "Неверная структура .ccjob: строка {}, столбец {}.",
            err.line(),
            err.column()
        )
    })?;
    let chain = matches!(&file.process, Process::MillChain { .. });
    let concordant = if chain {
        file.version == 2
    } else {
        file.version == VERSION
    };
    if !concordant {
        return Err(format!(
            "Версия проекта {} не поддерживается для этого вида процесса.",
            file.version
        ));
    }
    check_name(&file.name)?;
    match file.process {
        Process::Turn { setup } => Ok(Opened::Turn(file.name, turn::Job::new(setup)?)),
        Process::Mill { setup, bodies } => {
            let (document, part) = model(file.name, bodies)?;
            let setup = setup.resolve(&part)?;
            let job = mill::Job::restore(Arc::new(part), setup)?;
            Ok(Opened::Mill(document, job))
        }
        Process::MillChain {
            operations,
            active_id,
            next_id,
            bodies,
        } => {
            if operations.is_empty() || operations.len() > mill::MAX_OPERATIONS {
                return Err(format!(
                    "В цепочке должно быть от 1 до {} операций.",
                    mill::MAX_OPERATIONS
                ));
            }
            let (document, part) = model(file.name, bodies)?;
            let mut rows = Vec::with_capacity(operations.len());
            for saved in operations {
                rows.push(mill::Operation {
                    id: saved.id,
                    setup: saved.setup.resolve(&part)?,
                });
            }
            let active = rows
                .iter()
                .position(|operation| operation.id == active_id)
                .ok_or("Активная операция отсутствует в цепочке.")?;
            let plan = mill::Plan {
                operations: rows,
                active,
                next_id,
            };
            let job = mill::Job::restore_plan(Arc::new(part), plan)?;
            Ok(Opened::Mill(document, job))
        }
    }
}

fn model(name: String, bodies: Vec<Body>) -> Result<(Document, Part), String> {
    // Keep the v1 resource envelope even if the general importer grows.
    if bodies.is_empty() || bodies.len() > 128 {
        return Err("В проекте должно быть от 1 до 128 тел.".into());
    }
    let mut left = 20_000usize;
    let mut meshes = Vec::with_capacity(bodies.len());
    for body in bodies {
        left = left
            .checked_sub(body.triangles.len())
            .ok_or("В проекте больше 20 000 треугольников.")?;
        meshes.push(Mesh {
            node: Node::Model,
            vertices: body.triangles.into_iter().flatten().collect(),
            color: [0.69, 0.74, 0.78],
        });
    }
    // Recognition validates every triangle and the coordinate limits. The
    // viewport bounds and the pickable part must come from the very same mesh.
    let part = surfaces::recognize(&meshes)?;
    let points = meshes
        .iter()
        .flat_map(|mesh| mesh.vertices.iter().copied())
        .map(Vec3::from_array);
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for point in points.clone() {
        low = low.min(point);
        high = high.max(point);
    }
    let center = low * 0.5 + high * 0.5;
    let radius = points.map(|p| p.distance(center)).fold(0.0, f32::max);
    if !center.is_finite() || !radius.is_finite() || radius <= 0.0 {
        return Err("Некорректные границы встроенной модели.".into());
    }
    let document = Document {
        name,
        history: None,
        meshes,
        center,
        radius,
        has_machine: false,
        notes: vec!["Встроенная сетка проекта · мм. Записи съёма нет.".into()],
    };
    Ok((document, part))
}
