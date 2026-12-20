//! Sequential one-setup operation chains from CamCraft workbench B3/F1.2.
use super::{Accessories, Command, Job, Setup};
use crate::{
    post::{Axes, Process},
    tooling,
};
use std::sync::Arc;

#[cfg(test)]
mod tests;

pub(crate) const MAX_OPERATIONS: usize = 32;
pub(super) const MAX_CHAIN_MOVES: usize = 400_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Operation {
    pub id: u32,
    pub setup: Setup,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Plan {
    pub operations: Vec<Operation>,
    pub active: usize,
    pub next_id: u32,
}

#[derive(Clone)]
pub(super) struct Route {
    pub(super) path: Arc<camcraft_cl::cl::Toolpath>,
    pub(super) motion: super::MotionStats,
}

impl Plan {
    pub(crate) fn single(setup: Setup) -> Self {
        Self {
            operations: vec![Operation { id: 1, setup }],
            active: 0,
            next_id: 2,
        }
    }

    pub(crate) fn blocker(&self) -> Option<usize> {
        self.operations
            .iter()
            .take(self.active)
            .position(|operation| !operation.setup.build)
    }

    pub(super) fn invalidate(&mut self, from: usize) {
        for operation in self.operations.iter_mut().skip(from) {
            operation.setup.build = false;
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.operations.is_empty() || self.operations.len() > MAX_OPERATIONS {
            return Err(format!(
                "В цепочке должно быть от 1 до {MAX_OPERATIONS} операций."
            ));
        }
        if self.active >= self.operations.len() {
            return Err("Активная операция отсутствует в цепочке.".into());
        }
        let Some(first) = self.operations.first() else {
            return Err("В цепочке должна быть хотя бы одна операция.".into());
        };
        let mut open = false;
        for (index, operation) in self.operations.iter().enumerate() {
            if operation.id == 0 {
                return Err(row_error(index, "номер операции должен быть ненулевым"));
            }
            if operation.id >= self.next_id {
                return Err(row_error(
                    index,
                    "номер операции выходит за счётчик цепочки",
                ));
            }
            if self
                .operations
                .iter()
                .take(index)
                .any(|earlier| earlier.id == operation.id)
            {
                return Err(row_error(index, "номер операции повторяется"));
            }
            if self.operations.len() > 1 && operation.setup.axes != Axes::Three {
                return Err(row_error(
                    index,
                    "цепочка из нескольких операций доступна только в режиме «3 оси»",
                ));
            }
            if index > 0 && !same_shared(first.setup, operation.setup) {
                return Err(row_error(
                    index,
                    "общие параметры отличаются от операции 010",
                ));
            }
            if open && operation.setup.build {
                return Err(row_error(
                    index,
                    "построенные операции должны идти непрерывным префиксом",
                ));
            }
            open |= !operation.setup.build;
            validate_recipe(index, operation.setup)?;
        }
        Ok(())
    }
}

fn validate_recipe(index: usize, setup: Setup) -> Result<(), String> {
    setup
        .profile
        .validate(Process::Mill(setup.axes))
        .map_err(|error| row_error(index, &error))?;
    setup
        .validate_clearance()
        .map_err(|error| row_error(index, &error))?;
    setup
        .stock
        .validate()
        .map_err(|error| row_error(index, &error))?;
    setup
        .accessories
        .validate()
        .map_err(|error| row_error(index, &error))?;
    tooling::rates(setup.cut).map_err(|error| row_error(index, &error))?;
    Ok(())
}

fn same_shared(a: Setup, b: Setup) -> bool {
    a.stock == b.stock
        && a.axes == b.axes
        && a.profile == b.profile
        && a.cut.ap == b.cut.ap
        && a.cut.material == b.cut.material
        && a.accessories.without_datums() == b.accessories.without_datums()
}

pub(super) fn shared_changed(a: Setup, b: Setup) -> bool {
    !same_shared(a, b)
}

pub(super) fn propagate_shared(plan: &mut Plan, next: Setup) {
    for operation in &mut plan.operations {
        let setup = &mut operation.setup;
        setup.stock = next.stock;
        setup.axes = next.axes;
        setup.profile = next.profile;
        setup.cut.ap = next.cut.ap;
        setup.cut.material = next.cut.material;
        let accessories = setup.accessories;
        setup.accessories = Accessories {
            point: accessories.point,
            axis: accessories.axis,
            plane: accessories.plane,
            offset: accessories.offset,
            outline: accessories.outline,
            ..next.accessories.without_datums()
        };
    }
}

pub(super) fn position(index: usize) -> usize {
    index.saturating_add(1).saturating_mul(10)
}

fn row_error(index: usize, error: &str) -> String {
    format!("Операция {:03}: {error}", position(index))
}

pub(super) fn moves_error() -> String {
    "Суммарное число ходов цепочки превышает 400 000.".into()
}

pub(super) fn add_moves(total: &mut usize, moves: usize) -> Result<(), String> {
    let Some(sum) = total.checked_add(moves) else {
        return Err(moves_error());
    };
    if sum > MAX_CHAIN_MOVES {
        return Err(moves_error());
    }
    *total = sum;
    Ok(())
}

fn apply_chain(plan: &mut Plan, command: Command) -> Result<(), String> {
    match command {
        Command::Append => {
            if plan.operations.len() >= MAX_OPERATIONS {
                return Err(format!("В цепочке не более {MAX_OPERATIONS} операций."));
            }
            let Some(active) = plan.operations.get(plan.active).copied() else {
                return Err("Активная операция отсутствует в цепочке.".into());
            };
            if active.setup.axes != Axes::Three {
                return Err("Операции цепочки строятся только по +Z в режиме «3 оси».".into());
            }
            let id = plan.next_id;
            plan.next_id = plan
                .next_id
                .checked_add(1)
                .ok_or("Исчерпаны номера операций.")?;
            let mut setup = active.setup;
            setup.build = false;
            plan.operations.push(Operation { id, setup });
            plan.active = plan.operations.len().saturating_sub(1);
            Ok(())
        }
        Command::Activate(id) => {
            let Some(index) = plan
                .operations
                .iter()
                .position(|operation| operation.id == id)
            else {
                return Err(format!("Операция с номером {id} не найдена."));
            };
            if index == plan.active {
                return Ok(());
            }
            plan.active = index;
            Ok(())
        }
        Command::Earlier | Command::Later => {
            let len = plan.operations.len();
            let active = plan.active;
            let other = match command {
                Command::Earlier => active
                    .checked_sub(1)
                    .ok_or("Операция уже находится на краю списка.")?,
                _ if active.saturating_add(1) < len => active + 1,
                _ => return Err("Операция уже находится на краю списка.".into()),
            };
            if active >= len || other >= len {
                return Err("Активная операция отсутствует в цепочке.".into());
            }
            plan.operations.swap(active, other);
            plan.active = other;
            plan.invalidate(active.min(other));
            Ok(())
        }
        Command::Remove => {
            if plan.operations.len() == 1 {
                return Err("Нельзя удалить единственную операцию.".into());
            }
            if plan.active >= plan.operations.len() {
                return Err("Активная операция отсутствует в цепочке.".into());
            }
            let removed = plan.active;
            plan.operations.remove(removed);
            plan.active = removed.min(plan.operations.len().saturating_sub(1));
            plan.invalidate(removed);
            Ok(())
        }
        _ => Ok(()),
    }
}

impl Job {
    pub(super) fn apply_command(&mut self, command: Command) -> Result<(), String> {
        let old_plan = self.plan.clone();
        let previous = self.setup;
        let mut plan = old_plan.clone();
        let mut next = previous;
        let mut show_assembly = self.assembly_visible();
        match command {
            Command::Undo => {
                let target = self.undo.back().cloned().ok_or("Нет действия для отмены")?;
                self.install(target, show_assembly, false)?;
                self.undo.pop_back();
                self.redo.push(old_plan);
                return Ok(());
            }
            Command::Redo => {
                let target = self
                    .redo
                    .last()
                    .cloned()
                    .ok_or("Нет действия для повтора")?;
                self.install(target, show_assembly, false)?;
                self.redo.pop();
                self.push_undo(old_plan);
                return Ok(());
            }
            Command::Append
            | Command::Activate(_)
            | Command::Earlier
            | Command::Later
            | Command::Remove => {
                apply_chain(&mut plan, command)?;
            }
            Command::Select(face) => {
                if face != previous.face {
                    next.face = face;
                    next.accessories = previous.accessories.without_datums();
                    next.build = false;
                }
            }
            Command::Cut(cut) => {
                let mut cut = cut;
                if plan.operations.len() > 1 {
                    if cut.material != previous.cut.material {
                        return Err(
                            "Материал общий. Для другой заготовки создайте отдельный проект."
                                .into(),
                        );
                    }
                    if cut.tool != previous.cut.tool {
                        cut.ap = previous.cut.ap;
                    }
                }
                if cut != previous.cut {
                    next.cut = cut;
                    next.build = false;
                }
            }
            Command::Axes(axes) => {
                if axes != previous.axes {
                    if plan.operations.len() > 1 {
                        return Err(
                            "Оси общие для цепочки. Для другого режима создайте отдельный проект."
                                .into(),
                        );
                    }
                    next.axes = axes;
                    next.profile = crate::post::Profile::new(Process::Mill(axes));
                    next.build = false;
                }
            }
            Command::Profile(profile) => {
                if profile != previous.profile {
                    next.profile = profile;
                    next.build = false;
                }
            }
            Command::Accessories(value) => {
                // A datum is a reference, not a change to the cutting setup.
                if value.without_datums() != previous.accessories.without_datums() {
                    next.build = false;
                }
                next.accessories = value;
                show_assembly = false;
            }
            Command::Stock(value) => {
                if next.stock != value {
                    next.stock = value;
                    next.build = false;
                }
                show_assembly = false;
            }
            Command::Strategy(strategy) => {
                if strategy != previous.strategy {
                    next.strategy = strategy;
                    next.build = false;
                }
            }
            Command::Clearance(clearance_mm) => {
                if clearance_mm != previous.clearance_mm {
                    next.clearance_mm = clearance_mm;
                    next.build = false;
                }
            }
            Command::Build => {
                if let Some(index) = plan.blocker() {
                    return Err(format!(
                        "Сначала постройте операцию {:03}.",
                        position(index)
                    ));
                }
                next.build = true;
                show_assembly = false;
            }
            Command::Clear => next.build = false,
        }

        if !matches!(
            command,
            Command::Append
                | Command::Activate(_)
                | Command::Earlier
                | Command::Later
                | Command::Remove
        ) {
            if shared_changed(previous, next) {
                propagate_shared(&mut plan, next);
                plan.invalidate(0);
            }
            let Some(operation) = plan.operations.get_mut(plan.active) else {
                return Err("Активная операция отсутствует в цепочке.".into());
            };
            operation.setup = next;
            if previous.build && !next.build {
                plan.invalidate(plan.active);
            }
        }

        if plan == old_plan {
            if !show_assembly {
                self.show_assembly(false)?;
            }
            self.message = super::status(&self.part, previous, &self.rates);
            return Ok(());
        }
        self.install(plan, show_assembly, false)?;
        self.push_undo(old_plan);
        self.redo.clear();
        Ok(())
    }
}
