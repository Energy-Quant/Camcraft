//! Sequential one-setup operation browser for CamCraft workbench B3/F1.2.
use super::*;
use crate::mill::MAX_OPERATIONS;
use kit::{col, row, small, strong};

impl Desktop {
    pub(super) fn operations(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let plan = job.plan();
        let count = plan.operations.len();
        let revealed = plan
            .operations
            .get(plan.active)
            .map(|operation| (operation.id, plan.active));
        if self.draft.ops_revealed.get() != revealed {
            self.draft
                .ops_scroll
                .scroll_to_item(plan.active, ScrollStrategy::Nearest);
            self.draft.ops_revealed.set(revealed);
        }
        let rows = uniform_list(
            "operation-list",
            count,
            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                let Some(job) = this.draft.job.as_ref() else {
                    return Vec::new();
                };
                range
                    .filter_map(|index| operation_row(job, index, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.draft.ops_scroll)
        .h(px(30. * (count.min(3) as f32)))
        .flex_shrink_0()
        .w_full();

        let mut head = row()
            .w_full()
            .px(px(10.))
            .h(px(30.))
            .gap(px(6.))
            .bg(rgb(kit::HEAD))
            .child(strong(format!("Установ 1 · {count}")).flex_1().min_w_0());
        if count >= MAX_OPERATIONS {
            head = head.child(small(format!("Лимит {MAX_OPERATIONS}")));
        } else {
            head = head.child(
                button(
                    ("op-append", 0usize),
                    "Добавить копию выбранной операции в конец · Ctrl+D",
                    false,
                    cx,
                    |d, w, c| d.mill_command(Command::Append, w, c),
                )
                .aria_keyshortcuts("Control+D")
                .h(px(24.))
                .child("+ Копия"),
            );
        }

        let mut out = col().w_full().flex_shrink_0().child(head).child(rows);
        if count > 1 {
            out = out.child(command_row(job, self.draft.pending_op, cx));
        }
        out
    }

    pub(in crate::ui) fn confirm_mill_pending(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some((id, command)) = self.draft.pending_op.take() else {
            return;
        };
        if self.draft.job.as_ref().is_none_or(|job| {
            job.plan().operations.get(job.plan().active).map(|op| op.id) != Some(id)
        }) {
            return;
        }
        self.apply_confirmed_mill(command, w, cx);
    }
}

fn operation_row(job: &Job, index: usize, cx: &mut Context<Desktop>) -> Option<Div> {
    let operation = job.plan().operations.get(index)?;
    let id = operation.id;
    let setup = operation.setup;
    let position = (index + 1) * 10;
    let diameter = tooling::tools()
        .get(setup.cut.tool)
        .map(|tool| tool.diameter);
    let tool = diameter.map_or("инструмент вне каталога".into(), |d| {
        format!("Ø{d}")
    });
    let first_missing = job.plan().operations.iter().position(|op| !op.setup.build);
    let state = if setup.build {
        "Путь".into()
    } else if first_missing == Some(index) {
        "Построить".into()
    } else if let Some(wait) = first_missing {
        format!("Ждёт {:03}", (wait + 1) * 10)
    } else {
        "Построить".into()
    };
    let face = setup.face.map_or("без грани".into(), |face| {
        format!("грань {}", face + 1)
    });
    let on = job.plan().active == index;
    let text = format!("{position:03}  {} · {tool}", setup.strategy.label());
    let description = format!(
        "Активировать операцию {position:03}, {face}, {tool}, {state}. Структурные изменения требуют подтверждения."
    );
    let entry = button(
        ("op-row", id as usize),
        description,
        on,
        cx,
        move |d, w, c| d.mill_command(Command::Activate(id), w, c),
    )
    .aria_selected(on)
    .w_full()
    .h(px(30.))
    .rounded(px(0.))
    .pl(px(10.))
    .pr(px(8.))
    .gap(px(7.))
    .bg(rgb(if on { kit::SELECTED } else { kit::PANEL }))
    .border_l_2()
    .border_color(rgb(if on { kit::BLUE } else { kit::PANEL }))
    .child(div().min_w_0().flex_1().truncate().child(text))
    .child(small(state).text_color(rgb(if setup.build { kit::SOFT } else { kit::WARN })));
    Some(div().w_full().h(px(30.)).child(entry))
}

fn command_row(job: &Job, pending: Option<(u32, Command)>, cx: &mut Context<Desktop>) -> Div {
    if let Some((id, command)) = pending
        && job
            .plan()
            .operations
            .get(job.plan().active)
            .is_some_and(|operation| operation.id == id)
    {
        return confirm_row(job.plan().active, command, cx);
    }

    let plan = job.plan();
    let active = plan.active;
    let row_action = |ordinal: usize,
                      label: &'static str,
                      enabled: bool,
                      command: Command,
                      cx: &mut Context<Desktop>| {
        if enabled {
            button(("op-command", ordinal), label, false, cx, move |d, w, c| {
                d.mill_command(command, w, c)
            })
            .h(px(24.))
            .child(label)
            .into_any_element()
        } else {
            small(label)
                .px(px(7.))
                .h(px(24.))
                .flex()
                .items_center()
                .text_color(rgb(kit::SOFT))
                .into_any_element()
        }
    };
    row()
        .w_full()
        .h(px(30.))
        .px(px(8.))
        .gap(px(5.))
        .child(row_action(1, "Вверх", active > 0, Command::Earlier, cx))
        .child(row_action(
            2,
            "Вниз",
            active + 1 < plan.operations.len(),
            Command::Later,
            cx,
        ))
        .child(row_action(3, "Удалить", true, Command::Remove, cx))
}

fn confirm_row(index: usize, command: Command, cx: &mut Context<Desktop>) -> Div {
    let affected = if matches!(command, Command::Earlier) {
        index.saturating_sub(1)
    } else {
        index
    };
    let position = (affected + 1) * 10;
    let text = if matches!(command, Command::Remove) {
        format!("Убрать {position:03}?")
    } else {
        format!("С {position:03} заново")
    };
    row()
        .w_full()
        .h(px(30.))
        .px(px(8.))
        .gap(px(5.))
        .bg(rgb(kit::SELECTED))
        .child(small(text).flex_1().min_w_0())
        .child(
            button(
                ("op-confirm", index),
                format!("Да. Подтвердить изменение операции {position:03}; построенные ходы с этой позиции будут сняты."),
                false,
                cx,
                |d, w, c| d.confirm_mill_pending(w, c),
            )
            .h(px(24.))
            .child("Да"),
        )
        .child(
            button(
                ("op-cancel", index),
                "Нет. Отменить изменение цепочки без применения.",
                false,
                cx,
                |d, w, c| d.run_mill(Cmd::Cancel, w, c),
            )
            .h(px(24.))
            .child("Нет"),
        )
}
