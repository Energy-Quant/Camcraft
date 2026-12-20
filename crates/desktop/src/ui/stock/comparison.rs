//! Top-surface comparison readout for the CamCraft +Z dexel inspection.
use super::{Desktop, Frame, Inspection, kit};
use crate::mill::removal::{Comparison, Detail};
use crate::ui::{guide::Next, ribbon::Page, shell::Step};
use gpui::{prelude::*, *};
use kit::{col, row, small, strong};

impl Inspection {
    pub(in crate::ui) fn advice(&self, active: usize) -> Option<Step<Next>> {
        let (hint, label, action) = if self.view.compare {
            let text = if self.error.is_some() {
                "Показан номинал. Выключите карту, чтобы вернуться к остатку на том же ходе."
            } else if self.pending() {
                "Сравниваем остаток с моделью. Можно сменить ход, не дожидаясь расчёта."
            } else {
                "Только верх +Z, без поднутрений. Порог меняет цвет, не объём. Совпадение сеток не доказывает точность."
            };
            (text, "Без карты", Next::ToggleMap)
        } else if self.error.is_some() {
            (
                "Съём недоступен. Показан номинал. Проверьте параметры проходов.",
                "Стратегии",
                Next::Go(Page::Paths),
            )
        } else if self.pending() {
            (
                "Считаем остаток. Можно сменить ход, не дожидаясь результата.",
                "Подсказки · F1",
                Next::Help,
            )
        } else if self.position().is_none() {
            (
                if active > 0 {
                    "Номинал · Home — вход после предыдущих операций. Сравните верх с моделью."
                } else {
                    "Номинал · Home — исходный брусок. Сравните верх заготовки с моделью."
                },
                "Карта ΔZ",
                Next::ToggleMap,
            )
        } else {
            return None;
        };
        Some(Step::new("Съём", hint, label, action))
    }
}

impl Desktop {
    pub(in crate::ui) fn stock_comparison_strip(&self) -> Option<Stateful<Div>> {
        let state = &self.draft.stock;
        if !self.inspecting_stock() || !state.view.compare || self.error.is_some() {
            return None;
        }
        let mut strip = col()
            .id("stock-comparison")
            .w_full()
            .min_h(px(62.))
            .flex_shrink_0()
            .whitespace_normal()
            .role(Role::Status)
            .aria_label("Карта отклонений по Z и чувствительность к шагу сетки")
            .bg(rgb(kit::HEAD))
            .px(px(12.))
            .py(px(4.))
            .gap(px(2.))
            .border_b_1()
            .border_color(rgb(kit::LINE))
            .child(legend());
        if state.pending() {
            return Some(strip.child(small("Пересчёт карты…").text_color(rgb(kit::TEXT))));
        }
        let frame = state.frame.as_ref()?;
        let map = frame.comparison.as_ref()?;
        let coarse = map.coarse;
        if let Some(warning) = below_warning(map) {
            strip = strip.child(strong(warning).text_color(rgb(kit::BAD)));
        }
        if let Some(warning) = unknown_warning(map) {
            strip = strip.child(strong(warning).text_color(rgb(kit::WARN)));
        }
        if let Some(warning) = detail_warning(map.detail) {
            strip = strip.child(strong(warning).text_color(rgb(kit::WARN)));
        }
        Some(strip
            .child(small(format!(
                "На карте · избыток над моделью {} см³ · вне силуэта {} см³ · макс. выше {} мм / ниже {} мм",
                value(coarse.extra_mm3 / 1000.), value(coarse.outside_mm3 / 1000.),
                value(coarse.max_extra_mm), value(coarse.max_below_mm)
            )).text_color(rgb(kit::TEXT)))
            .child(small(sensitivity(frame, map))))
    }
}

fn legend() -> Div {
    let mut line = row().w_full().flex_wrap().gap(px(10.)).child(strong("ΔZ"));
    for (color, hue, name) in [
        (0xc6d7e6, "Серо-голубой", "В пределах порога"),
        (0xf2aa4c, "Янтарный", "Выше порога"),
        (
            0xb88aed,
            "Фиолетовый",
            "Вне модели, включая сквозные отверстия",
        ),
        (0xf15b57, "Красный", "Ниже порога"),
        (0x555b64, "Тёмно-серый", "Нет данных"),
    ] {
        line = line.child(
            row()
                .id(hue)
                .role(Role::Group)
                .aria_label(format!("{hue}: {name}"))
                .gap(px(4.))
                .child(
                    div()
                        .size(px(12.))
                        .rounded(px(2.))
                        .bg(rgb(color))
                        .border_1()
                        .border_color(rgb(kit::MUTED)),
                )
                .child(small(name).text_color(rgb(kit::TEXT))),
        );
    }
    line
}

// Preserve small, nonzero discrepancies instead of printing a reassuring zero.
fn value(x: f64) -> String {
    if x == 0. {
        return "0.000".into();
    }
    if x.abs() < 0.001 {
        format!("{x:.2e}")
    } else {
        format!("{x:.3}")
    }
}

fn below_warning(map: &Comparison) -> Option<String> {
    let [a, b, c] = [map.coarse, map.fine, map.shifted];
    [a, b, c]
        .into_iter()
        .any(|d| d.below_mm3 > 0. || d.max_below_mm > 0.)
        .then(|| {
            format!(
                "Ниже модели! Глубина (карта / h/2 / сдвиг): {} / {} / {} мм. Проверьте проходы.",
                value(a.max_below_mm),
                value(b.max_below_mm),
                value(c.max_below_mm)
            )
        })
}

fn unknown_warning(map: &Comparison) -> Option<String> {
    let (a, b, c) = (
        map.coarse.unknown_mm2,
        map.fine.unknown_mm2,
        map.shifted.unknown_mm2,
    );
    (a > 0. || b > 0. || c > 0.).then(|| {
        format!(
            "Сравнение неполное · без выборки (карта / h/2 / сдвиг): {} / {} / {} мм²",
            value(a),
            value(b),
            value(c)
        )
    })
}

fn detail_warning(detail: Detail) -> Option<String> {
    match detail {
        Detail::NoHint => None,
        Detail::Incomplete => {
            Some("Не все контуры проверены на узкие участки. Проверьте их отдельно.".into())
        }
        Detail::Narrow { body, face, gap_mm } => {
            let gap = if gap_mm < 0.00001 {
                value(gap_mm)
            } else {
                format!("{gap_mm:.5}")
            };
            Some(format!(
                "Тело {body} · грань {face}: между кромками {gap} мм — меньше шага. Проверьте контур на модели."
            ))
        }
    }
}

fn sensitivity(frame: &Frame, map: &Comparison) -> String {
    let delta = |a: f64, b: f64| value((a - b).abs() / 1000.);
    let excess = map.coarse.extra_mm3 + map.coarse.outside_mm3;
    format!(
        "Изменение объёма, см³ (h/2 / сдвиг XY на h/2) · съём {} / {} · суммарный избыток {} / {}",
        delta(frame.removed_mm3, map.fine_removed_mm3),
        delta(frame.removed_mm3, map.shifted_removed_mm3),
        delta(excess, map.fine.extra_mm3 + map.fine.outside_mm3),
        delta(excess, map.shifted.extra_mm3 + map.shifted.outside_mm3)
    )
}

#[cfg(test)]
mod tests {
    use super::{Comparison, Detail, below_warning, detail_warning, unknown_warning};

    #[test]
    fn warn_even_for_fine_only_or_subthreshold_discrepancies() {
        let mut map = Comparison {
            tolerance_mm: 0.05,
            coarse: Default::default(),
            fine: Default::default(),
            fine_pitch: 0.1,
            fine_removed_mm3: 0.,
            shifted: Default::default(),
            shifted_removed_mm3: 0.,
            detail: Detail::NoHint,
        };
        assert!(below_warning(&map).is_none() && unknown_warning(&map).is_none());
        map.fine.max_below_mm = 0.1;
        map.fine.unknown_mm2 = 0.0001;
        assert!(below_warning(&map).unwrap().contains("0.100"));
        assert!(unknown_warning(&map).unwrap().contains("1.00e-4"));
        map.fine = Default::default();
        map.coarse.max_below_mm = 0.01;
        assert!(below_warning(&map).unwrap().contains("0.010"));
        assert_eq!(super::value(-0.), "0.000");
        map.coarse = Default::default();
        map.shifted.max_below_mm = 0.002;
        map.shifted.unknown_mm2 = 0.0003;
        assert!(below_warning(&map).unwrap().contains("0.002"));
        assert!(unknown_warning(&map).unwrap().contains("3.00e-4"));
        assert!(detail_warning(Detail::Incomplete).is_some());
        assert!(
            detail_warning(Detail::Narrow {
                body: 2,
                face: 5,
                gap_mm: 0.03125
            })
            .unwrap()
            .contains("Тело 2 · грань 5")
        );
    }
}
