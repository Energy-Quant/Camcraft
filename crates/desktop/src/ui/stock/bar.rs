//! Three-axis stock controls and grid readout from CamCraft's milling inspection brief.
use super::{Inspection, StockView, total};
use crate::{
    mill::{Command, Job, Origin, StockSpec},
    post::Axes,
    ui::{Desktop, kit, ribbon::Page, workspace::button},
};
use gpui::{prelude::*, *};
use kit::{col, group, row, small, strong, tiles};

impl Desktop {
    pub(in crate::ui) fn stock_bar(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        if job.setup.axes != Axes::Three {
            return group(
                "Съём · только 3 оси",
                tiles().child(small("Нужна верхняя плоскость +Z.")).child(
                    button(
                        "stock-axes",
                        "Выбор осей",
                        false,
                        cx,
                        |d, w, cx| d.select_page(Page::Home, w, cx),
                    )
                    .child("Выбор осей"),
                ),
            );
        }
        let state = &self.draft.stock;
        let size = job.blank().map_or_else(
            |_| small("Нет габаритов").text_color(rgb(kit::WARN)),
            |blank| {
                let [x, y, z] = blank.size();
                strong(format!("{x:.2} × {y:.2} × {z:.2}")).text_size(px(12.))
            },
        );
        let dimensions = col().gap(px(3.)).child(size).child(
            button(
                "stock-cut",
                "Изменить ap в режимах",
                false,
                cx,
                |d, w, cx| d.select_page(Page::Cut, w, cx),
            )
            .text_size(px(12.))
            .child(format!("Сверху ap {} · Режимы", job.setup.cut.ap)),
        );
        let failed = self.error.is_some();
        let fit = |g: Div| g.when(self.compact, |g| g.px(px(3.)));
        if let Some(index) = job.plan().blocker()
            && let Some(previous) = job.plan().operations.get(index)
        {
            let id = previous.id;
            let label = format!("К {:03}", (index + 1) * 10);
            let jump = button(
                "stock-blocker",
                format!("Перейти к операции {:03}", (index + 1) * 10),
                false,
                cx,
                move |d, w, c| d.mill_command(Command::Activate(id), w, c),
            )
            .bg(rgb(kit::PRIMARY))
            .font_weight(FontWeight::SEMIBOLD)
            .px(px(12.))
            .child(label);
            return row()
                .child(fit(group("Брусок XYZ · мм", dimensions)))
                .child(fit(allowance(job.setup.stock, cx)))
                .child(fit(origin(job.setup.stock, cx)))
                .child(fit(group("Нет входного остатка", tiles().child(jump))));
        }
        row()
            .child(fit(group("Брусок XYZ · мм", dimensions)))
            .child(fit(allowance(job.setup.stock, cx)))
            .child(fit(origin(job.setup.stock, cx)))
            .child(fit(navigation(
                state,
                total(job),
                failed,
                job.plan().active,
                cx,
            )))
            .child(fit(readout(state, failed, job.plan().active)))
            .child(fit(map_controls(state.view, failed, cx)))
    }
}

fn allowance(spec: StockSpec, cx: &mut Context<Desktop>) -> Div {
    let change = |delta: f64, cx: &mut Context<Desktop>| {
        let (id, text) = if delta > 0. {
            ("stock-plus", "+")
        } else {
            ("stock-minus", "−")
        };
        let side_mm = (spec.side_mm + delta).clamp(0., 100.);
        let control = if side_mm != spec.side_mm {
            let next = StockSpec { side_mm, ..spec };
            button(
                id,
                format!("Припуск на сторону: {side_mm} мм"),
                false,
                cx,
                move |d, w, cx| d.mill_command(Command::Stock(next), w, cx),
            )
            .aria_description("Шаг 0,5 мм. Изменение уберёт проходы.")
        } else {
            disabled(id, "Предел припуска 0…100 мм")
        };
        control.w(px(26.)).px(px(0.)).child(text)
    };
    group(
        "XY на сторону · мм",
        col()
            .items_center()
            .gap(px(3.))
            .child(
                tiles()
                    .child(change(-0.5, cx))
                    .child(strong(format!("{:.3}", spec.side_mm)))
                    .child(change(0.5, cx)),
            )
            .child(small("Шаг 0,5 · 0…100")),
    )
}

fn origin(spec: StockSpec, cx: &mut Context<Desktop>) -> Div {
    let mut choices = tiles();
    for (id, text, origin) in [
        ("stock-center", "Центр", Origin::Center),
        ("stock-corner", "Угол", Origin::Corner),
    ] {
        let selected = spec.origin == origin;
        let next = StockSpec { origin, ..spec };
        choices = choices.child(
            button(
                id,
                format!("Локальный ноль: {text}"),
                selected,
                cx,
                move |d, w, cx| {
                    if !selected {
                        d.mill_command(Command::Stock(next), w, cx);
                    }
                },
            )
            .aria_selected(selected)
            .aria_description("Верх бруска. Смена нуля уберёт проходы.")
            .child(text),
        );
    }
    group(
        "Ноль · не WCS",
        col()
            .items_center()
            .gap(px(3.))
            .child(choices)
            .child(small("Верх · угол min XY")),
    )
}

fn disabled(id: &'static str, hint: &'static str) -> Stateful<Div> {
    row()
        .id(id)
        .role(Role::Button)
        .aria_label(hint)
        .justify_center()
        .opacity(0.45)
        .h(px(26.))
}

fn navigation(
    state: &Inspection,
    last: usize,
    failed: bool,
    active: usize,
    cx: &mut Context<Desktop>,
) -> Div {
    let current = state.position();
    let step = current.unwrap_or(0);
    let mut views = tiles();
    for (id, label, target) in [
        ("stock-model", "Деталь", None),
        (
            "stock-blank",
            if active > 0 {
                "Вход"
            } else {
                "Брусок"
            },
            Some(0),
        ),
        ("stock-final", "Итог", Some(last)),
    ] {
        let control = if failed {
            disabled(id, "Ошибка просмотра")
        } else if id == "stock-final" && last == 0 {
            disabled(id, "Для итога постройте проходы")
        } else {
            button(
                id,
                label,
                state.error.is_none() && current == target,
                cx,
                move |d, w, cx| d.show_stock(target, w, cx),
            )
        };
        views = views.child(control.px(px(6.)).text_size(px(12.)).child(label));
    }
    let mut steps = tiles().justify_center();
    for (id, label, hint, target) in [
        ("stock-back", "←", "На ход назад", step.saturating_sub(1)),
        ("stock-half", "½", "Середина маршрута", last / 2),
        (
            "stock-next",
            "→",
            "На ход вперёд",
            step.saturating_add(1).min(last),
        ),
    ] {
        let control = if failed || last == 0 || current == Some(target) {
            disabled(id, hint)
        } else {
            button(id, hint, false, cx, move |d, w, cx| {
                d.show_stock(Some(target), w, cx)
            })
        };
        steps = steps.child(control.w(px(42.)).child(label));
    }
    group(
        "Ходы · Home / End",
        col().gap(px(3.)).child(views).child(steps),
    )
}

fn readout(state: &Inspection, failed: bool, active: usize) -> Div {
    let rows = if failed {
        small("Ошибка просмотра").text_color(rgb(kit::BAD))
    } else if let Some(f) = &state.frame {
        let operation = (active + 1) * 10;
        let heading = if f.total > 0 {
            strong(format!("{operation:03} · Ход {} / {}", f.step, f.total))
        } else {
            strong(format!("{operation:03} · без проходов"))
        };
        let pitch = f.comparison.as_ref().map_or_else(
            || format!("Шаг сетки {:.4} мм", f.pitch),
            |map| format!("h и h/2: {:.5} / {:.5} мм", f.pitch, map.fine_pitch),
        );
        col()
            .child(heading)
            .child(small(format!(
                "Съём {:+.3} · ост. {:.3}",
                f.operation_mm3 / 1000.,
                f.remaining_mm3 / 1000.
            )))
            .child(small(pitch))
    } else if state.pending() {
        small(format!("Расчёт · ход {}…", state.position().unwrap_or(0)))
    } else if state.error.is_some() {
        small("Ошибка · вид детали").text_color(rgb(kit::BAD))
    } else {
        small("Номинал · без съёма")
    };
    group("Оценка объёма · см³", rows.min_w(px(206.)))
}

fn map_controls(view: StockView, failed: bool, cx: &mut Context<Desktop>) -> Div {
    let toggle = if failed {
        disabled("stock-map", "Ошибка просмотра")
    } else {
        button(
            "stock-map",
            "Карта ΔZ",
            view.compare,
            cx,
            |d, w, cx| d.change_map(false, w, cx),
        )
        .aria_toggled(view.compare.into())
        .aria_description(
            "Сравнить верх заготовки с моделью или вернуться к обычному виду на том же ходе.",
        )
    };
    let caption = view.threshold.label();
    let cycle = if failed {
        disabled("stock-threshold", "Ошибка просмотра")
    } else {
        button(
            "stock-threshold",
            format!(
                "Порог цвета {caption}. Включить карту с порогом {}",
                view.threshold.next().label()
            ),
            false,
            cx,
            |d, w, cx| d.change_map(true, w, cx),
        )
    };
    group(
        "Сравнение",
        col()
            .gap(px(3.))
            .child(
                toggle
                    .min_w(px(86.))
                    .px(px(4.))
                    .text_size(px(12.))
                    .child(if view.compare {
                        "Карта ΔZ ✓"
                    } else {
                        "Карта ΔZ"
                    }),
            )
            .child(
                cycle
                    .px(px(4.))
                    .text_size(px(12.))
                    .child(format!("{caption} ↻")),
            ),
    )
}
