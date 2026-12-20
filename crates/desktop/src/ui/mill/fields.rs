//! Ribbon fields and filtered choices over CamCraft's tool catalog and cutting data.
use super::*;
use kit::{col, row, small};

impl Desktop {
    pub(super) fn numeric_pair(
        &self,
        title: &'static str,
        fields: [Field; 2],
        cut: Cut,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut controls = col().gap(px(3.));
        let mut caption = title;
        for field in fields {
            if self.draft.edit.as_ref().is_some_and(|e| e.field == field) {
                caption = field.info(cut).0;
            }
            controls = controls.child(self.numeric(field, cut, cx));
        }
        kit::group(caption, controls)
    }

    fn numeric(&self, field: Field, cut: Cut, cx: &mut Context<Self>) -> Div {
        let (name, value, _) = field.info(cut);
        let id = field as usize;
        let line = row()
            .w(px(if self.compact { 178. } else { 198. }))
            .h(px(28.))
            .gap(px(3.))
            .flex_shrink_0();
        if let Some(edit) = self.draft.edit.as_ref().filter(|e| e.field == field) {
            // Use the full pair width for exact entry. The caption names the active field.
            let text = if edit.replace {
                edit.text.clone()
            } else {
                format!("{}│", edit.text)
            };
            return line
                .child(
                    div()
                        .id(("mill-edit", id))
                        .role(Role::Status)
                        .aria_label(format!("{name}: {}", edit.text))
                        .flex_1()
                        .min_w_0()
                        .bg(rgb(if edit.replace {
                            kit::SELECTED
                        } else {
                            kit::INPUT
                        }))
                        .border_1()
                        .border_color(rgb(if self.draft.error.is_some() {
                            kit::BAD
                        } else {
                            kit::BLUE
                        }))
                        .rounded(px(4.))
                        .text_right()
                        .text_size(px(if self.compact && edit.text.len() > 15 {
                            10.
                        } else {
                            12.
                        }))
                        .px(px(3.))
                        .py(px(3.))
                        .overflow_hidden()
                        .child(text),
                )
                .child(
                    button(
                        "accept",
                        "Принять значение",
                        true,
                        cx,
                        |d, w, cx| d.run_mill(Cmd::Commit, w, cx),
                    )
                    .aria_keyshortcuts("Enter")
                    .px(px(0.))
                    .w(px(22.))
                    .child("↵"),
                )
                .child(
                    button(
                        "cancel-input",
                        "Отменить ввод",
                        false,
                        cx,
                        |d, w, cx| d.run_mill(Cmd::Cancel, w, cx),
                    )
                    .aria_keyshortcuts("Escape")
                    .px(px(0.))
                    .w(px(30.))
                    .child("Esc"),
                );
        }
        let adjust =
            |cx: &mut Context<Self>, key: &'static str, sign: f64, symbol: &'static str| {
                button(
                    (key, id),
                    format!("{key} {name}"),
                    false,
                    cx,
                    move |d, w, cx| d.run_mill(Cmd::Step(field, sign), w, cx),
                )
                .w(px(if self.compact { 21. } else { 22. }))
                .px(px(0.))
                .child(symbol)
            };
        let label = if self.compact && field == Field::Plunge {
            "Врез., %"
        } else {
            name
        };
        line.child(small(label).flex_1().min_w_0().truncate())
            .child(adjust(cx, "Уменьшить", -1., "−"))
            .child(
                button(
                    ("number", id),
                    format!("Изменить {name}, {value}"),
                    false,
                    cx,
                    move |d, w, cx| d.run_mill(Cmd::Edit(field), w, cx),
                )
                .w(px(if self.compact { 63. } else { 72. }))
                .px(px(3.))
                .justify_end()
                .bg(rgb(kit::INPUT))
                .border_1()
                .border_color(rgb(kit::LINE))
                .text_size(px(12.))
                .child(number(value)),
            )
            .child(adjust(cx, "Увеличить", 1., "+"))
    }

    pub(super) fn selector(&self, which: Choice, cut: Cut, cx: &mut Context<Self>) -> Div {
        let (name, current, _) = which.info(cut);
        let text = which.text(current);
        let open = self.draft.expanded(self.page) == Some(Extra::Options(which));
        let tool = matches!(which, Choice::Tool | Choice::Holder);
        let width = match (tool, self.compact) {
            (true, true) => 224.,
            (true, false) => 268.,
            (false, true) => 145.,
            (false, false) => 179.,
        };
        row().gap(px(6.)).child(
            button(
                ("choice", which as usize),
                format!("{name}, {text}"),
                open,
                cx,
                move |d, w, cx| d.run_mill(Cmd::Toggle(Extra::Options(which)), w, cx),
            )
            .aria_expanded(open)
            .aria_description(which.hint())
            .w(px(width))
            .justify_between()
            .h(px(28.))
            .border_1()
            .border_color(rgb(if open { kit::BLUE } else { kit::LINE }))
            .when(!open, |el| el.bg(rgb(kit::INPUT)))
            .child(div().min_w_0().truncate().child(text))
            .child(if open { "▴" } else { "▾" }),
        )
    }

    pub(super) fn mill_options(&self, which: Choice, cut: Cut, cx: &mut Context<Self>) -> Div {
        let indices = which.indices(cut);
        if indices.is_empty() {
            return small("Нет подходящих вариантов в каталоге.")
                .text_color(rgb(kit::WARN))
                .p(px(10.));
        }
        let (_, current, _) = which.info(cut);
        let height = indices.len().min(6) as f32 * 30.;
        let list = uniform_list(
            ("mill-options", which as usize),
            indices.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|row| {
                        let &ix = indices.get(row)?;
                        let selected = ix == current;
                        let cursor = row == this.draft.cursor;
                        let mut text = which.text(ix);
                        if which == Choice::Tool
                            && let Some(t) = tooling::tools().get(ix)
                        {
                            text.push_str(&format!(
                                "    ·    {}    ·    Хвостовик Ø{} мм    ·    Кромка {} мм",
                                t.kind, t.shank, t.flute
                            ));
                        }
                        let entry = button(
                            ("option", ix),
                            text.clone(),
                            selected,
                            cx,
                            move |d, w, cx| d.run_mill(Cmd::Choose(which, ix), w, cx),
                        )
                        .aria_selected(selected)
                        .w_full()
                        .justify_start()
                        .h(px(28.))
                        .border_1()
                        .border_color(transparent_black())
                        .when(cursor, |el| el.border_color(rgb(kit::BLUE)))
                        .when(!selected, |el| el.bg(rgb(kit::PANEL)))
                        .child(div().min_w_0().flex_1().truncate().child(text))
                        .when(selected, |el| {
                            el.child(small("Выбрано").text_color(rgb(kit::SOFT)))
                        });
                        Some(div().h(px(30.)).w_full().child(entry))
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.draft.options_scroll)
        .flex_1()
        .min_h_0();
        col().h(px(height)).flex_shrink_0().px(px(10.)).child(list)
    }
}

// Never feed a rounded display string back into Edit.
pub(super) fn number(value: f64) -> String {
    let exact = value.to_string();
    if exact.len() <= 8 {
        return exact;
    }
    let fixed = format!("{value:.5}");
    let short = fixed.trim_end_matches('0').trim_end_matches('.');
    if matches!(short, "0" | "-0") || short.len() > 7 {
        format!("≈{value:.2e}")
    } else {
        format!("≈{short}")
    }
}

impl Choice {
    pub(super) fn info(self, cut: Cut) -> (&'static str, usize, usize) {
        match self {
            Self::Tool => ("Фреза / сверло", cut.tool, tooling::tools().len()),
            Self::Holder => (
                "Совместимые патроны HSK-A63",
                cut.holder,
                tooling::holders().len(),
            ),
            Self::Material => ("Материал", cut.material, tooling::materials().len()),
            Self::Coolant => ("Охлаждение", cut.coolant, tooling::coolants().len()),
        }
    }

    pub(super) fn hint(self) -> &'static str {
        match self {
            Self::Tool => "Смена инструмента заменит патрон, вылет и режимы.",
            Self::Holder => "Подбор по диаметру хвостовика. Проверьте зажим.",
            Self::Material => "Смена материала обновит Vc и fz.",
            Self::Coolant => "Внутренняя подача СОЖ не подтверждена.",
        }
    }

    pub(super) fn indices(self, cut: Cut) -> Vec<usize> {
        (0..self.info(cut).2)
            .filter(|&ix| self != Self::Holder || tooling::fits(cut.tool, ix))
            .collect()
    }

    pub(super) fn selected_row(self, cut: Cut) -> usize {
        let current = self.info(cut).1;
        self.indices(cut)
            .iter()
            .position(|&ix| ix == current)
            .unwrap_or_default()
    }

    pub(super) fn text(self, i: usize) -> String {
        match self {
            Self::Tool => tooling::tools()
                .get(i)
                .map(|t| format!("{} · Ø{} мм", t.name, t.diameter)),
            Self::Holder => tooling::holders()
                .get(i)
                .map(|h| format!("{} · {} мм", h.name, h.gauge)),
            Self::Material => tooling::materials().get(i).map(|s| s.to_string()),
            Self::Coolant => tooling::coolants().get(i).map(|s| s.to_string()),
        }
        .unwrap_or_else(|| "Нет в каталоге".into())
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, Cut, tooling};

    #[test]
    fn holder_list_maps_visible_rows_to_compatible_catalog_indices() {
        let cut = Cut::default();
        let choice = Choice::Holder;
        let indices = choice.indices(cut);
        assert_eq!(indices.get(choice.selected_row(cut)), Some(&cut.holder));
        for ix in 0..tooling::holders().len() {
            assert_eq!(indices.contains(&ix), tooling::fits(cut.tool, ix));
            assert_eq!(choice.change(cut, ix).is_ok(), indices.contains(&ix));
        }
        assert!(choice.change(cut, usize::MAX).is_err());
        assert!(Choice::Coolant.change(cut, usize::MAX).is_err());
    }
}
