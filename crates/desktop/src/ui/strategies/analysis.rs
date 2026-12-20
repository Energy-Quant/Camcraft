//! Inspection of CamCraft's confirmed face planes using the unsigned vector dot product.
use super::{Axes, Command, Desktop, Job, button, kit, pair};
use glam::DVec3;
use gpui::{prelude::*, *};
use kit::{col, group, row, small, strong, tiles};

// Recognition canonicalizes the sign. Compare unoriented axes in model space;
// scale first so even very small or very large finite normals can be normalized.
fn inclination(normal: DVec3) -> Option<f64> {
    let scale = normal.abs().max_element();
    if !normal.is_finite() || scale == 0. {
        return None;
    }
    let unit = (normal / scale).try_normalize()?;
    Some(unit.dot(DVec3::Z).abs().clamp(0., 1.).acos().to_degrees())
}

fn orientation(job: &Job) -> Div {
    let body = match job.datum.and_then(|datum| inclination(datum.normal)) {
        Some(angle) => col()
            .gap(px(1.))
            .child(strong(format!("К оси Z детали: {angle:.2}°")))
            .child(small("Знак нормали не определён"))
            .child(small("Это не углы станка")),
        None => pair(
            strong(if job.setup.face.is_some() {
                "Плоскость не подтверждена"
            } else {
                "Нет выбранной грани"
            })
            .text_color(rgb(kit::WARN)),
            small("Выберите плоскую грань"),
        ),
    };
    group("Нормаль грани", body)
}

fn faces(job: &Job, cx: &mut Context<Desktop>) -> Div {
    let count = job.part.faces.len();
    let number = match job.setup.face {
        Some(i) => format!("Грань {} из {count}", i.saturating_add(1)),
        None => format!("Граней: {count}"),
    };
    let heading = strong(number)
        .id("inspect-face")
        .aria_label(super::face_summary(job).unwrap_or_else(str::to_owned));
    let mut steps = tiles();
    for (prev, id, name, label, key) in [
        (true, "face-prev", "Предыдущая грань", "↑ Назад", "ArrowUp"),
        (
            false,
            "face-next",
            "Следующая грань",
            "↓ Далее",
            "ArrowDown",
        ),
    ] {
        if count < 2 && (prev || count == 0 || job.setup.face.is_some()) {
            continue;
        }
        steps = steps.child(
            button(id, name, false, cx, move |d, w, cx| {
                if let Some(index) = d.draft.adjacent_face(prev) {
                    d.mill_command(Command::Select(Some(index)), w, cx);
                }
            })
            .aria_keyshortcuts(key)
            .aria_description("Смена грани убирает построения по прежней грани")
            .child(if count == 1 { "Выбрать" } else { label }),
        );
    }
    group("Выбор грани", pair(heading, steps))
}

impl Desktop {
    pub(super) fn inspection_bar(
        &self,
        job: &Job,
        limit: &'static str,
        cx: &mut Context<Self>,
    ) -> Div {
        let warning = "Сбросит пост и проходы";
        let reset = button("inspect-three", "3 оси", false, cx, |d, w, cx| {
            d.mill_command(Command::Axes(Axes::Three), w, cx)
        })
        .aria_description(warning)
        .child("3 оси");
        row()
            .flex_shrink_0()
            .child(faces(job, cx))
            .child(orientation(job))
            .child(group(
                job.setup.axes.label(),
                pair(
                    strong("Анализ граней"),
                    small(limit).text_color(rgb(kit::WARN)),
                ),
            ))
            .child(group(
                "К плоским проходам",
                pair(reset, small(warning).text_color(rgb(kit::WARN))),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{DVec3, inclination};

    #[test]
    fn normal_angle_ignores_sign_and_scale() {
        let n = DVec3::new(3., 4., 5.);
        for scale in [1., -1., 1e-300, -1e300] {
            assert!((inclination(n * scale).unwrap() - 45.).abs() < 1e-10);
        }
        assert_eq!(inclination(-DVec3::Z), Some(0.));
        assert_eq!(inclination(DVec3::X), Some(90.));
    }

    #[test]
    fn invalid_normals_have_no_angle() {
        for n in [
            DVec3::ZERO,
            DVec3::splat(f64::NAN),
            DVec3::splat(f64::INFINITY),
        ] {
            assert!(inclination(n).is_none());
        }
    }
}
