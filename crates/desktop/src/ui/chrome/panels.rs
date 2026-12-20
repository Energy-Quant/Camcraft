//! Left browser and recorded-frame readouts from CamCraft's viewer and impeller format.
use super::*;
use crate::{types::Frame, ui::worker::Summary};

fn value(label: &'static str, text: String, color: u32) -> Div {
    row()
        .justify_between()
        .gap(px(6.))
        .flex_shrink_0()
        .whitespace_nowrap()
        .child(kit::small(label))
        .child(kit::small(text).text_color(rgb(color)))
}

fn readings(width: f32) -> Div {
    kit::col()
        .w(px(width))
        .h(px(58.))
        .justify_center()
        .gap(px(3.))
}

fn coordinates(frame: Frame) -> impl Iterator<Item = Div> {
    ["X", "Y", "Z", "A", "C"]
        .into_iter()
        .zip(frame.pose)
        .map(|(axis, coordinate)| {
            let unit = if matches!(axis, "A" | "C") {
                "°"
            } else {
                " мм"
            };
            value(axis, format!("{coordinate:.3}{unit}"), TEXT)
        })
}

fn material(frame: Frame) -> Div {
    readings(174.)
        .child(value("Снято", volume(frame.removed, 1), TEXT))
        .child(value(
            "Сверх модели",
            volume(frame.extra, 1),
            if frame.extra > 0. { WARN } else { TEXT },
        ))
        .child(value(
            "Зарез",
            volume(frame.gouge, 3),
            if frame.gouge > 0. { kit::BAD } else { TEXT },
        ))
}

fn node(image: Icon, label: impl Into<SharedString>) -> Div {
    row()
        .px(px(12.))
        .h(px(30.))
        .gap(px(8.))
        .flex_shrink_0()
        .child(kit::icon(image))
        .child(div().min_w_0().truncate().child(label.into()))
}

impl Desktop {
    pub(in crate::ui) fn chrome_panels(&self, viewport: Div, cx: &mut Context<Self>) -> Div {
        let Some(summary) = self.summary.as_ref().filter(|_| self.error.is_none()) else {
            return viewport;
        };
        let left = kit::panel_widths(self.compact).0;
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .p(px(8.))
            .gap(px(8.))
            .when(self.browser, |body| {
                body.child(self.browser_panel(summary, left, cx))
            })
            .child(viewport.min_w_0())
    }

    fn browser_panel(&self, summary: &Summary, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let wrap = |body: Div| {
            kit::panel(width)
                .max_h_full()
                .occlude()
                .child(kit::cap("Браузер", Icon::Browser))
                .child(body.id("document-browser").overflow_y_scroll().pb(px(6.)))
                .into_any_element()
        };
        let mut browser = kit::col()
            .pt(px(4.))
            .child(node(Icon::Cube, summary.name.clone()).font_weight(FontWeight::SEMIBOLD));
        if summary.frames == 0 {
            return wrap(browser);
        }
        if summary.has_machine {
            browser = browser.child(node(Icon::Machine, "5-осевой станок").pl(px(28.)));
        }
        if let Some((r, _)) = summary.cutter {
            browser = browser.child(node(Icon::Tool, format!("Фреза Ø{} мм", 2. * r)).pl(px(28.)));
        }
        let shown = displayed_frame(self.shown, summary.frames);
        let at_end = shown == Some(summary.frames.saturating_sub(1));
        let active = shown
            .filter(|_| !at_end)
            .and_then(|index| summary.labels.get(index))
            .map(|l| l.stage.as_str());
        let mut stages = kit::col().flex_shrink_0().px(px(5.)).gap(px(1.));
        for (id, stage, image) in [
            ("stage-face", "face", Icon::Face),
            ("stage-rough", "rough", Icon::Rough),
            ("stage-plus", "plus", Icon::Finish),
            ("stage-minus", "minus", Icon::Finish),
        ] {
            stages = stages.child(self.control(
                id,
                stage_name(stage),
                Some(image),
                Action::Stage(stage),
                active == Some(stage),
                summary.stages.contains_key(stage),
                cx,
            ));
        }
        wrap(
            browser
                .child(kit::rule().mt(px(4.)))
                .child(kit::section("Этапы обработки"))
                .child(stages.child(self.control(
                    "stage-end",
                    "Конец обработки",
                    Some(Icon::Stock),
                    Action::Seek(usize::MAX),
                    at_end,
                    true,
                    cx,
                ))),
        )
    }

    pub(super) fn frame_groups(&self, summary: &Summary, compact: bool) -> Div {
        let groups = row().flex_shrink_0();
        let Some(index) = displayed_frame(self.shown, summary.frames) else {
            let state = match self.shown {
                Some(s) if s.mode == Mode::Model => "Номинальная форма",
                Some(_) => "Кадр вне записи",
                None => "Загрузка кадра…",
            };
            return groups.child(kit::group(
                "Просмотр",
                readings(150.).child(kit::strong(state)),
            ));
        };
        let mut info = readings(144.).child(value(
            "Кадр",
            format!("{index} / {}", summary.frames.saturating_sub(1)),
            SOFT,
        ));
        if let Some(label) = summary.labels.get(index) {
            info = info.child(
                kit::small(format!(
                    "{} · {}",
                    stage_name(&label.stage),
                    motion_name(&label.motion)
                ))
                .text_color(rgb(TEXT)),
            );
            if label.blade >= 0 {
                info = info.child(kit::small(format!(
                    "Лопатка {}",
                    label.blade.saturating_add(1)
                )));
            }
        } else {
            info = info.child(kit::small("Нет метки кадра").text_color(rgb(WARN)));
        }
        let groups = groups.child(kit::group("История", info));
        let Some(frame) = self.stats else {
            return groups.child(
                kit::small("Нет данных кадра")
                    .px(px(10.))
                    .text_color(rgb(WARN)),
            );
        };
        groups
            .child(kit::group("Материал", material(frame)))
            .when(!compact, |groups| {
                let mut axes = coordinates(frame);
                groups.child(kit::group(
                    "Координаты",
                    row()
                        .gap(px(16.))
                        .child(readings(94.).children(axes.by_ref().take(3)))
                        .child(readings(74.).children(axes)),
                ))
            })
    }

    // In the header's vertical flow, never over the measured viewport.
    pub(super) fn frame_details(&self, summary: &Summary, compact: bool) -> Stateful<Div> {
        let mut details = kit::col()
            .id("frame-properties")
            .role(Role::Group)
            .aria_label("Свойства записи")
            .max_h(px(112.))
            .overflow_y_scroll()
            .flex_shrink_0()
            .border_b_1()
            .border_color(rgb(LINE))
            .bg(rgb(kit::HEAD))
            .px(px(14.))
            .py(px(6.))
            .gap(px(4.));
        let line = |id: &'static str, title: &'static str| {
            row()
                .id(id)
                .overflow_x_scroll()
                .h(px(22.))
                .flex_shrink_0()
                .gap(px(20.))
                .child(kit::strong(title).w(px(98.)).flex_shrink_0())
        };
        if compact && summary.frames > 0 {
            let pose = line("frame-pose", "Координаты");
            if displayed_frame(self.shown, summary.frames).is_some()
                && let Some(frame) = self.stats
            {
                details = details.child(pose.children(coordinates(frame)));
            } else if self.shown.is_none() && self.scene.mode == Mode::Preview {
                // Reserve the row before the first camera measurement.
                details = details.child(pose.child(kit::small("Загрузка кадра…")));
            }
        }
        if summary.pitch.is_some() || summary.cutter.is_some() {
            let mut params = line("frame-parameters", "Параметры");
            if let Some(pitch) = summary.pitch {
                params = params.child(value("Шаг сетки", format!("{pitch:.3} мм"), TEXT));
            }
            if let Some((radius, flute)) = summary.cutter {
                params = params
                    .child(value("Радиус фрезы", format!("{radius:.2} мм"), TEXT))
                    .child(value("Длина кромки", format!("{flute:.2} мм"), TEXT));
            }
            details = details.child(params);
        }
        details.children(summary.notes.iter().map(|note| {
            kit::small(note.clone())
                .text_color(rgb(WARN))
                .flex_shrink_0()
        }))
    }
}

// A small but nonzero gouge must never read as zero after rounding.
pub(super) fn volume(amount: f64, precision: usize) -> String {
    if amount != 0. && amount.abs() < 0.0005 {
        format!("{amount:.3e} см³")
    } else if amount != 0. && amount.abs() < 0.05 {
        format!("{amount:.3} см³")
    } else {
        format!("{amount:.precision$} см³")
    }
}

fn motion_name(motion: &str) -> &str {
    match motion {
        "cut" => "Резание",
        "link" => "Переход",
        "lift" => "Отвод",
        other => other,
    }
}

pub(super) fn stage_name(stage: &str) -> &str {
    match stage {
        "face" => "Торцевание",
        "rough" => "Черновая",
        "plus" => "Лопатка +",
        "minus" => "Лопатка −",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::volume;

    #[test]
    fn recorded_volumes_are_already_in_cubic_centimetres() {
        assert_eq!(volume(1250.9, 1), "1250.9 см³");
        assert_eq!(volume(50.8, 1), "50.8 см³");
        assert_eq!(volume(0., 3), "0.000 см³");
    }

    #[test]
    fn one_removed_nominal_cell_is_not_reported_as_zero_gouge() {
        let cell = 0.5_f64.powi(3) / 1000.;
        assert_eq!(volume(cell, 3), "1.250e-4 см³");
        assert_eq!(volume(cell * 8., 1), "0.001 см³");
    }
}
