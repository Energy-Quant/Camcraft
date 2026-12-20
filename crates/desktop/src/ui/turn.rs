//! CamCraft's offline X1 workbench: GPUI task ribbon, setup browser and XZ draft.
mod controls;
mod plot;

use super::{Desktop, kit, ribbon::Page, workspace::button};
use crate::turn::{Cycle, Job, Setup};
use gpui::{prelude::*, *};
use kit::{Icon, col, row, small, strong};

impl Desktop {
    pub(super) fn turning_bar(&self, cx: &mut Context<Self>) -> Div {
        let Some(job) = &self.turn else {
            return row()
                .px(px(12.))
                .child(small("Откройте или создайте токарное задание."));
        };
        controls::bar(job, self.page, self.compact, self.browser, cx)
    }

    pub(super) fn turning_body(&self, cx: &mut Context<Self>) -> Div {
        let Some(job) = &self.turn else {
            return col()
                .flex_1()
                .justify_center()
                .items_center()
                .gap(px(6.))
                .child(strong("Нет токарного задания"))
                .child(small("Новый → Точение или откройте проект .ccjob"));
        };
        let compact = self.compact || self.page == Page::Mcp;
        let body = div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .gap(px(8.))
            .p(px(8.))
            .when(self.browser, |body| {
                body.child(browser(job, &self.turn_name, self.page, compact, cx))
            })
            .child(drawing(job, compact));
        col()
            .flex_1()
            .overflow_hidden()
            .child(body)
            .child(status(job, compact))
    }
}

fn browser(job: &Job, name: &str, page: Page, compact: bool, cx: &mut Context<Desktop>) -> Div {
    let s = job.setup;
    let mut tree = col()
        .id("turn-tree")
        .role(Role::Group)
        .aria_label("Состав токарного задания")
        .overflow_y_scroll()
        .flex_1()
        .p(px(6.))
        .gap(px(3.))
        .child(strong(name.to_owned()).truncate().px(px(6.)).py(px(5.)));
    for (target, glyph, title, detail) in [
        (
            Page::Home,
            Icon::Turn,
            "Ступенчатый вал",
            format!(
                "Ø{} → Ø{} · L {} мм",
                s.body_diameter, s.neck_diameter, s.length
            ),
        ),
        (
            Page::Fixture,
            Icon::Stock,
            "Пруток",
            format!("Ø{} × {} мм", s.stock_diameter, s.stock_length),
        ),
        (
            Page::Tool,
            Icon::Tool,
            "Вершина резца",
            format!("R {} мм", s.nose_radius),
        ),
        (
            Page::Cut,
            Icon::Machine,
            "Режимы",
            format!("{} об/мин · ap {}", s.rpm, s.depth),
        ),
        (
            Page::Paths,
            Icon::Path,
            "Циклы",
            format!("Проходов: {}", job.plan.passes.len()),
        ),
    ] {
        let selected = page == target;
        tree = tree.child(
            button(
                ("turn-node", target as usize),
                format!("{title}: {detail}. Перейти к параметрам"),
                selected,
                cx,
                move |d, w, c| d.select_page(target, w, c),
            )
            .aria_selected(selected)
            .w_full()
            .h(px(44.))
            .justify_start()
            .gap(px(8.))
            .when(!selected, |item| item.bg(rgb(kit::PANEL)))
            .child(kit::icon(glyph))
            .child(
                col()
                    .child(div().child(title))
                    .child(small(detail).truncate()),
            ),
        );
    }
    for cycle in [Cycle::Face, Cycle::Rough, Cycle::Finish] {
        let count = job.plan.count(cycle);
        tree = tree.child(
            row()
                .h(px(24.))
                .pl(px(31.))
                .pr(px(9.))
                .flex_shrink_0()
                .gap(px(6.))
                .when(count == 0, |el| el.opacity(0.55))
                .child(div().size(px(6.)).rounded_full().bg(rgb(ink(cycle))))
                .child(small(cycle.label()).flex_1())
                .child(small(count.to_string())),
        );
    }
    kit::panel(kit::panel_widths(compact).0)
        .child(kit::cap("Браузер", Icon::Browser))
        .child(tree)
}

fn ink(cycle: Cycle) -> u32 {
    match cycle {
        Cycle::Face => kit::WARN,
        Cycle::Rough => kit::BLUE,
        Cycle::Finish => kit::OK,
        Cycle::All => kit::TEXT,
    }
}

fn drawing(job: &Job, compact: bool) -> Div {
    let setup = job.setup;
    let legend = row()
        .justify_center()
        .flex_shrink_0()
        .h(px(32.))
        .gap(px(if compact { 9. } else { 18. }))
        .child(small("Номинал").text_color(rgb(kit::TEXT)))
        .child(small("Подача:"))
        .children(
            [Cycle::Face, Cycle::Rough, Cycle::Finish]
                .into_iter()
                .filter(|&cycle| matches!(setup.cycle, Cycle::All) || setup.cycle == cycle)
                .map(|cycle| small(cycle.label()).text_color(rgb(ink(cycle)))),
        )
        .child(small("┄ Быстрый ход").text_color(rgb(kit::SOFT)));
    col()
        .flex_1()
        .overflow_hidden()
        .rounded(px(7.))
        .border_1()
        .border_color(rgb(kit::LINE))
        .bg(rgb(kit::BG))
        .child(
            row()
                .h(px(36.))
                .flex_shrink_0()
                .gap(px(12.))
                .px(px(12.))
                .bg(rgb(kit::HEAD))
                .child(strong("XZ · X по диаметру"))
                .child(small(setup.cycle.scope()).min_w_0().truncate())
                .when(!compact, |el| {
                    el.child(div().flex_1())
                        .child(small("Траектория центра скругления · мм"))
                }),
        )
        .child(plot::drawing(job))
        .child(legend)
}

fn status(job: &Job, compact: bool) -> Div {
    let plan = &job.plan;
    let message = format!(
        "{} прох. · по подаче {:.1} мм / {:.1} с",
        plan.passes.len(),
        plan.feed_mm,
        plan.feed_seconds
    );
    let warning = if compact {
        "Эскиз · без проверки столкновений и УП"
    } else {
        "Учебный эскиз · съём и столкновения не проверены · без УП"
    };
    kit::status()
        .child(small(warning).text_color(rgb(kit::WARN)))
        .child(div().flex_1())
        .child(
            small(message)
                .text_color(rgb(kit::TEXT))
                .min_w_0()
                .truncate(),
        )
}
