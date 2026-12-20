//! Photon operation browser in native plan order from the CamCraft desktop brief.
use super::*;

pub(super) fn object_name<'a>(job: &'a Job, op: &Operation) -> &'a str {
    job.doc()
        .object(op.object_id)
        .map(|object| object.name.as_str())
        .unwrap_or("Нет объекта")
}

pub(super) fn swatch(mode: Mode) -> Div {
    div()
        .size(px(9.))
        .rounded(px(2.))
        .bg(rgb(color(mode)))
        .flex_shrink_0()
}

impl LaserPane {
    pub(super) fn navigator(&self, job: &Job, compact: bool, cx: &mut Context<Self>) -> Div {
        let ops = &job.doc().operations;
        if ops.is_empty() {
            return kit::panel(kit::panel_widths(compact).0)
                .child(kit::cap("Браузер", Icon::Browser))
                .child(kit::section("Нет операций"))
                .child(small("Добавьте фигуру на вкладке «Операции». Размеры и режим задаются в параметрах (I).").px_3())
                .child(small("После импорта SVG или PNG проверьте размеры и параметры, затем включите операцию пробелом.").p_3());
        }
        let selected = self.selected();
        let mut stages = col().flex_shrink_0().child(
            row()
                .justify_between()
                .flex_shrink_0()
                .child(kit::section("Режимы").h(px(24.)))
                .child(small("Вкл / всего").mr(px(12.))),
        );
        for mode in [Mode::Engrave, Mode::Fill, Mode::Raster, Mode::Cut] {
            let group = ops.iter().filter(|op| op.mode == mode);
            let Some(first) = group.clone().next() else {
                continue;
            };
            let count = group.clone().count();
            let enabled = group.filter(|op| op.enabled).count();
            stages = stages.child(
                control(
                    format!("photon-first-{}", mode.ru()),
                    format!("Перейти к первой операции «{}»", mode.ru()),
                    Cmd::Apply(Change::Select(first.id)),
                    self.can_edit(),
                    cx,
                )
                .justify_start()
                .h(px(26.))
                .gap(px(9.))
                .px(px(12.))
                .bg(rgb(PANEL))
                .child(swatch(mode))
                .child(
                    div()
                        .flex_1()
                        .child(mode.ru())
                        .when(selected.is_some_and(|op| op.mode == mode), |d| {
                            d.text_color(rgb(SOFT)).font_weight(FontWeight::SEMIBOLD)
                        }),
                )
                .child(small(format!("{enabled} / {count}"))),
            );
        }

        let list = uniform_list(
            "photon-ops",
            ops.len(),
            cx.processor(|pane, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| pane.item(index, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.list)
        .flex_1()
        .min_h_0()
        .w_full();

        kit::panel(kit::panel_widths(compact).0)
            .child(kit::cap("Браузер", Icon::Browser).child(small(format!(
                "Вкл. {}",
                ops.iter().filter(|op| op.enabled).count()
            ))))
            .child(stages)
            .child(rule())
            .child(kit::section(format!("Порядок операций · {}", ops.len())).h(px(24.)))
            .child(list)
    }

    fn item(&self, index: usize, cx: &mut Context<Self>) -> Option<Div> {
        let job = self.job.as_ref()?;
        let op = job.doc().operations.get(index)?;
        let name = object_name(job, op);
        let selected = Some(op.id) == job.selected;
        let state = if op.enabled { "Вкл" } else { "Выкл" };
        let label = format!("{} · {} · {name} · ×{}", index + 1, op.mode.ru(), op.passes);
        let background = if selected { SELECTED } else { PANEL };
        let pick = control(
            format!("photon-select-{}", op.id),
            label,
            Cmd::Apply(Change::Select(op.id)),
            self.can_edit(),
            cx,
        )
        .aria_selected(selected)
        .flex_1()
        .min_w_0()
        .h(px(28.))
        .gap(px(7.))
        .px(px(6.))
        .justify_start()
        .bg(rgb(background))
        .child(small(format!("{:02}", index + 1)).flex_shrink_0())
        .child(swatch(op.mode))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(name.to_owned())
                .when(!op.enabled, |d| d.text_color(rgb(MUTED))),
        )
        .when(op.passes > 1, |d| {
            d.child(small(format!("×{}", op.passes)).flex_shrink_0())
        });
        let toggle = control(
            format!("photon-toggle-{}", op.id),
            format!("Операция {} · {state} · переключить", index + 1),
            Cmd::Toggle(op.id),
            self.can_edit(),
            cx,
        )
        .aria_toggled(op.enabled.into())
        .px(px(0.))
        .w(px(42.))
        .bg(rgb(background))
        .text_size(px(12.))
        .text_color(rgb(if op.enabled { SOFT } else { MUTED }))
        .child(state);
        Some(
            row()
                .h(px(28.))
                .w_full()
                .bg(rgb(background))
                .child(
                    div()
                        .flex_shrink_0()
                        .w(px(3.))
                        .h_full()
                        .when(selected, |d| d.bg(rgb(BLUE))),
                )
                .child(pick)
                .child(toggle),
        )
    }
}
