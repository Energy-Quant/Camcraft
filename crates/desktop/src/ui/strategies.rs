//! Path controls and axis requirements from CamCraft's workbench design (A5, E5–E7).
mod analysis;

use super::{Desktop, kit, workspace::button};
use crate::{
    mill::{Command, Job, MotionStats},
    post::Axes,
    strategy::Strategy,
    tooling,
};
use gpui::{prelude::*, *};
use kit::{Icon, col, group, row, small, strong, tile, tiles};

pub(super) const PLUNGE_NOTE: &str =
    "Врезание по Z условное: способность фрезы резать центром не подтверждена.";
const LINK_COLOR: u32 = 0x68ddef;

// The inspection ribbon and the preflight message describe the same restriction.
pub(super) fn limitation(axes: Axes) -> Option<&'static str> {
    match axes {
        Axes::Three => None,
        Axes::Four => Some("Нет развёртки и подачи с поворотом"),
        Axes::Indexed => Some("Нет расчёта индексации и отвода"),
        Axes::Five => Some("Нет расчёта ориентации в резе и RTCP"),
    }
}

fn pair(first: impl IntoElement, second: impl IntoElement) -> Div {
    kit::col()
        .h(px(60.))
        .justify_center()
        .gap(px(3.))
        .child(first)
        .child(second)
}

// Full description for the compact face selector and the read-only snapshot.
pub(super) fn face_summary(job: &Job) -> Result<String, &'static str> {
    let Some(index) = job.setup.face else {
        return Ok("Грань не выбрана".into());
    };
    let face = job
        .part
        .faces
        .get(index)
        .ok_or("Выбранная грань отсутствует.")?;
    Ok(format!(
        "Тело {} · грань {} (ID {}) · Z макс. {} мм · {:.2} мм² · внутренних контуров: {}",
        face.body.saturating_add(1),
        index.saturating_add(1),
        face.id,
        face.z,
        face.area,
        face.holes
    ))
}

fn selection(job: &Job) -> Div {
    let face = match job.setup.face.and_then(|index| job.part.faces.get(index)) {
        Some(face) if face.eligible => strong(format!("Z грани {:.3} мм", face.z)),
        _ => strong("Нужна верхняя грань").text_color(rgb(kit::WARN)),
    };
    let tool = match tooling::tools().get(job.setup.cut.tool) {
        Some(tool) if tool.flat => small(format!("Концевая Ø{} мм", tool.diameter)),
        _ => small("Нужна плоская фреза").text_color(rgb(kit::WARN)),
    };
    let direction = match job.setup.strategy {
        Strategy::Parallel => "+X · шаг по Y",
        Strategy::Alternate => "±X · шаг по Y",
        Strategy::Cross => "+Y · шаг по X",
    };
    group(
        "Грань, фреза и шаг",
        col()
            .gap(px(2.))
            .child(face)
            .child(tool)
            .child(small(format!("{direction} {:.3} мм", job.setup.cut.ae))),
    )
}

fn clearance(job: &Job, cx: &mut Context<Desktop>) -> Div {
    let current = job.setup.clearance_mm;
    let step = |up: bool, cx: &mut Context<Desktop>| {
        let (id, label, next) = if up {
            ("clearance-plus", "+", current + 1.)
        } else {
            ("clearance-minus", "−", current - 1.)
        };
        let cell = if (1.0..=100.0).contains(&next) {
            button(
                id,
                format!("Зазор над заготовкой: {next} мм"),
                false,
                cx,
                move |d, w, cx| d.mill_command(Command::Clearance(next), w, cx),
            )
            .aria_description("Шаг 1 мм. Изменение уберёт проходы.")
        } else {
            row()
                .id(id)
                .role(Role::Button)
                .aria_label(format!("Зазор {label} · предел 1…100 мм"))
                .opacity(0.45)
                .justify_center()
        };
        cell.h(px(28.)).w(px(28.)).px(px(0.)).child(label)
    };
    let controls = tiles()
        .justify_center()
        .child(step(false, cx))
        .child(
            row()
                .w(px(55.))
                .h(px(26.))
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(kit::INPUT))
                .child(strong(format!("{current}")).truncate()),
        )
        .child(step(true, cx));
    let plane = match job.motion.filter(|_| job.setup.build) {
        Some(m) => small(format!("Z переходов {:.3} мм", m.safe_z)).text_color(rgb(LINK_COLOR)),
        None => small("1…100 мм · шаг 1 мм"),
    };
    group("Зазор над заготовкой · мм", pair(controls, plane))
}

// Keep the snapshot and the colored legend on the same distances and time bases.
pub(super) fn motion_lines(job: &Job, m: MotionStats) -> [String; 3] {
    [
        format!(
            "Рез XY: {} отр. · {:.2} мм · {:.2} с",
            job.segments, job.length_mm, job.seconds
        ),
        format!("Переходы и отводы: {:.2} мм", m.link_mm),
        format!("Врезание Z: {:.2} мм · {:.2} с", m.plunge_mm, m.plunge_s),
    ]
}

fn movement(job: &Job) -> Div {
    let (caption, [cut, links, plunge]) = if job.setup.build {
        let Some(m) = job.motion else {
            return group(
                "Траектория",
                small("Нет данных о ходах").text_color(rgb(kit::BAD)),
            );
        };
        ("Время без переходов · не цикл", motion_lines(job, m))
    } else if let Ok(rates) = &job.rates {
        (
            "Движения и подачи",
            [
                format!("Рез XY: {:.1} мм/мин", rates.feed),
                "Переходы и отводы".into(),
                format!("Врезание Z: {:.1} мм/мин", rates.plunge),
            ],
        )
    } else {
        return div();
    };
    group(
        caption,
        col()
            .gap(px(2.))
            .child(small(cut).text_color(rgb(kit::WARN)))
            .child(small(links).text_color(rgb(LINK_COLOR)))
            .child(small(plunge).text_color(rgb(kit::OK))),
    )
}

impl Desktop {
    pub(super) fn strategies_bar(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let setup = job.setup;
        if let Some(limit) = limitation(setup.axes) {
            return self.inspection_bar(job, limit, cx);
        }

        let mut choices = tiles();
        for value in Strategy::ALL {
            let (id, glyph) = match value {
                Strategy::Parallel => ("strategy-parallel", Icon::Fill),
                Strategy::Alternate => ("strategy-alternate", Icon::Moves),
                Strategy::Cross => ("strategy-cross", Icon::Path),
            };
            let active = value == setup.strategy;
            let label = value.label();
            let name = if active {
                format!("Стратегия: {label} · выбрано")
            } else {
                format!("Стратегия: {label}")
            };
            let select = button(id, name, active, cx, move |d, w, cx| {
                d.mill_command(Command::Strategy(value), w, cx)
            });
            let width = if self.compact { 70. } else { 82. };
            choices = choices.child(tile(select, glyph, label, width, active));
        }
        row()
            .flex_shrink_0()
            .child(group("Направление · 3 оси", choices))
            .child(clearance(job, cx))
            .child(self.mill_paths(job, cx))
            .child(selection(job))
            .child(movement(job))
    }
}

#[cfg(test)]
mod tests {
    use super::{Axes, limitation};

    #[test]
    fn only_three_axes_offer_the_planar_generator() {
        assert!(limitation(Axes::Three).is_none());
        assert!(limitation(Axes::Four).unwrap().contains("поворот"));
        assert!(limitation(Axes::Indexed).unwrap().contains("индексац"));
        assert!(limitation(Axes::Five).unwrap().contains("RTCP"));
    }
}
