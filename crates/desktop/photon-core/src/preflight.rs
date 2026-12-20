//! Офлайн-проверка готовности документа для выбранного контроллера.

use std::collections::{HashMap, HashSet};

use crate::model::{Document, Error, LocatedError, Stroke, validate_indexed};
use crate::{grbl, plan};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Grbl,
    Ruida,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug)]
pub struct Issue {
    pub message: String,
    pub object_id: Option<u64>,
    pub operation_id: Option<u64>,
    pub severity: Severity,
}

#[derive(Debug, Default)]
pub struct Report {
    pub issues: Vec<Issue>,
}

impl Report {
    pub fn blocked(&self) -> bool {
        self.issues
            .iter()
            .any(|issue| issue.severity == Severity::Error)
    }

    fn error(&mut self, err: LocatedError) {
        let location = match (err.object_id, err.operation_id) {
            (Some(obj), Some(op)) => format!("Операция №{op}, объект №{obj} — "),
            (Some(obj), None) => format!("Объект №{obj} — "),
            (None, Some(op)) => format!("Операция №{op} — "),
            (None, None) => String::new(),
        };
        self.issues.push(Issue {
            message: format!("{location}{}", err.error),
            object_id: err.object_id,
            operation_id: err.operation_id,
            severity: Severity::Error,
        });
    }
}

/// Проверяет документ и один полный план в памяти. Для GRBL дополнительно
/// блокирует включённые операции без рабочих ходов.
pub fn inspect(doc: &Document, target: Target) -> Report {
    let mut report = Report::default();
    let mismatch = match (doc.machine_target.as_deref(), target) {
        (Some("grbl"), Target::Ruida) => Some(("GRBL", "Ruida RD")),
        (Some("ruida"), Target::Grbl) => Some(("Ruida RD", "GRBL")),
        _ => None,
    };
    if let Some((saved, requested)) = mismatch {
        report.issues.push(Issue {
            message: format!(
                "В документе выбран контроллер {saved}. Запрошена проверка для {requested}."
            ),
            object_id: None,
            operation_id: None,
            severity: Severity::Warning,
        });
    }

    #[cfg(not(feature = "ruida"))]
    if target == Target::Ruida {
        report
            .error(Error::Format("Экспорт Ruida RD не поддерживается в этой сборке".into()).into());
        return report;
    }

    let objects = match validate_indexed(doc) {
        Ok(objects) => objects,
        Err(err) => {
            report.error(err);
            return report;
        }
    };
    let assigned: HashSet<_> = doc.operations.iter().map(|op| op.object_id).collect();
    for obj in &doc.objects {
        if !assigned.contains(&obj.id) {
            report.issues.push(Issue {
                message: format!("Объект №{} «{}» без назначенной операции", obj.id, obj.name),
                object_id: Some(obj.id),
                operation_id: None,
                severity: Severity::Warning,
            });
        }
    }

    let active = || doc.operations.iter().filter(|op| op.enabled);
    if active().next().is_none() {
        report.error(Error::Format("Пустое задание: включите хотя бы одну операцию".into()).into());
        return report;
    }
    #[cfg(feature = "ruida")]
    if target == Target::Ruida
        && let Err(err) = crate::ruida::check_layer_count(active())
    {
        report.error(err);
    }
    for op in active() {
        let check = match target {
            Target::Grbl if op.power_pct == 0.0 => Err(Error::Format(
                "нулевая мощность; задайте мощность или отключите операцию явно".into(),
            )),
            Target::Grbl => Ok(()),
            #[cfg(feature = "ruida")]
            Target::Ruida => crate::ruida::check_operation(op),
            #[cfg(not(feature = "ruida"))]
            Target::Ruida => unreachable!("проверено выше"),
        };
        if let Err(err) = check {
            report.error(LocatedError::at_operation(err, op));
        }
    }
    if report.blocked() {
        return report;
    }

    let strokes = match plan::plan_validated(doc, &objects) {
        Ok(strokes) => strokes,
        Err(err) => {
            report.error(err);
            return report;
        }
    };
    match target {
        Target::Grbl => inspect_grbl(doc, &strokes, &mut report),
        #[cfg(feature = "ruida")]
        Target::Ruida => {
            if let Err(err) = crate::ruida::prepare_job(doc, strokes) {
                report.error(err);
            }
        }
        #[cfg(not(feature = "ruida"))]
        Target::Ruida => unreachable!("проверено выше"),
    }
    report
}

fn inspect_grbl(doc: &Document, strokes: &[Stroke], report: &mut Report) {
    let operations: HashMap<_, _> = doc.operations.iter().map(|op| (op.id, op)).collect();
    let mut checked = HashSet::new();
    let mut failed = HashSet::new();
    let mut points = Vec::new();
    for stroke in strokes {
        let id = stroke.operation_id;
        if failed.contains(&id) {
            continue;
        }
        let result = grbl::prepare_stroke(doc, stroke, &mut points).and_then(|mode| {
            if mode.is_none() {
                return Err(Error::Degenerate(
                    "рабочий штрих пропускается при экспорте GRBL".into(),
                ));
            }
            Ok(())
        });
        match result {
            Ok(()) => {
                checked.insert(id);
            }
            Err(error) => {
                failed.insert(id);
                report.error(LocatedError::at_operation(error, operations[&id]));
            }
        }
    }
    for op in doc.operations.iter().filter(|op| op.enabled) {
        if !checked.contains(&op.id) && !failed.contains(&op.id) {
            report.error(LocatedError::at_operation(
                Error::Degenerate("операция не даёт рабочих штрихов для GRBL".into()),
                op,
            ));
        }
    }
}
