//! Milling viewport, camera dock and status from the CamCraft workbench layout brief.
use super::*;
use crate::ui::{
    accessories::fixture_scope,
    strategies::{PLUNGE_NOTE, limitation},
};
use kit::{Icon, col, icon, row, small};

const REVIEW_NOTE: &str = "IRONMAC IMU-5X-400 PRO · по центру стола, не WCS · углы осмотра, не УП";

impl Draft {
    // Use the browser's body order and the same wraparound as the arrow keys.
    pub(in crate::ui) fn adjacent_face(&self, previous: bool) -> Option<usize> {
        let job = self.job.as_ref()?;
        self.face_tree(job).next(job.setup.face, previous)
    }
}

impl Desktop {
    pub(in crate::ui) fn mill_body(
        &self,
        job: &Job,
        viewport: Div,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut body = div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .bg(rgb(kit::FIELD))
            .p(px(8.))
            .gap(px(8.));
        if self.browser {
            body = body.child(self.faces(job, kit::panel_widths(self.compact).0, cx));
        }
        // The camera dock has its own row outside the pickable model rectangle.
        body.child(
            col().flex_1().gap(px(8.)).child(viewport).child(
                row()
                    .justify_center()
                    .flex_shrink_0()
                    .child(self.mill_dock(cx)),
            ),
        )
    }

    fn mill_dock(&self, cx: &mut Context<Self>) -> Div {
        let hnc = self.hnc_ready();
        let tight = hnc && self.compact && self.browser && self.page == Page::Mcp;
        let mut dock = kit::dock();
        for (id, text, view, key) in [
            ("iso", if hnc { "Деталь" } else { "3D" }, View::Part, "1"),
            ("top", "Сверху", View::Top, "2"),
            ("front", "Спереди", View::Front, "3"),
            ("right", "Справа", View::Right, "4"),
            ("mill-machine", "Станок", View::Machine, "6"),
            ("mill-table", "Стол", View::Table, "5"),
        ] {
            if !hnc && review::machine_view(view) {
                continue;
            }
            let active = self.scene.view == view;
            dock = dock.child(
                button(id, text, active, cx, move |d, w, c| {
                    d.act(Action::View(view), w, c)
                })
                .aria_selected(active)
                .aria_keyshortcuts(key)
                .when(tight, |el| el.px(px(4.)).text_size(px(12.)))
                .when(!active, |el| el.bg(rgb(kit::HEAD)))
                .child(text),
            );
        }
        dock.child(div().w(px(1.)).h(px(18.)).bg(rgb(kit::LINE)))
            .child(
                button("fit", "Вписать", false, cx, |d, w, c| {
                    d.act(Action::Fit, w, c)
                })
                .aria_keyshortcuts("F")
                .bg(rgb(kit::HEAD))
                .child(icon(Icon::Fit))
                .when(!tight, |el| el.child("Вписать")),
            )
    }

    pub(in crate::ui) fn mill_footer(&self, job: &Job) -> Div {
        let reviewing = review::machine_view(self.scene.view) && self.hnc_ready();
        let (message, color) = if self.page == Page::Stock && self.error.is_some() {
            (
                "Ошибка просмотра. Откройте документ повторно.".into(),
                kit::BAD,
            )
        } else if let Some(error) = &self.draft.error {
            let message = if reviewing {
                format!("{REVIEW_NOTE}. {error}")
            } else {
                error.clone()
            };
            (message, kit::BAD)
        } else if let Some(edit) = &self.draft.edit {
            let name = edit.field.info(job.setup.cut).0;
            (
                format!(
                    "{name}: {}   ·   Точка или запятая   ·   Enter — принять, Esc — отменить",
                    edit.text
                ),
                kit::SOFT,
            )
        } else if reviewing {
            (REVIEW_NOTE.into(), kit::WARN)
        } else if self.page == Page::Stock {
            self.draft.stock.status(job)
        } else if let Some(reason) = build_blocker(job) {
            let message = if job.assembly_visible() {
                format!("Осмотр сборки · B — к детали. {reason}")
            } else {
                reason
            };
            (message, kit::WARN)
        } else if job.assembly_visible() {
            (
                "Осмотр сборки · B — вернуться к детали. Это не проверка столкновений.".into(),
                kit::TEXT,
            )
        } else if self.page == Page::Fixture && job.setup.accessories.plate {
            (fixture_scope(job), kit::TEXT)
        } else if job.setup.build {
            built_status(job)
        } else if matches!(self.page, Page::Paths | Page::Cut) {
            let message = if job.setup.accessories.plate {
                format!("Проверка зазоров до оснастки — только при построении. {PLUNGE_NOTE}")
            } else if self.page == Page::Paths {
                PLUNGE_NOTE.into()
            } else {
                format!("Enter — построить черновик. {PLUNGE_NOTE}")
            };
            (message, kit::TEXT)
        } else if job.setup.accessories.plate {
            (fixture_scope(job), kit::TEXT)
        } else {
            (job.message.clone(), kit::TEXT)
        };
        let updating = self
            .shown
            .is_none_or(|s| s.overlay_revision != self.scene.overlay_revision)
            && self.error.is_none();
        let total = self.advisory_count(job);
        kit::status()
            .h_auto()
            .min_h(px(40.))
            .py(px(4.))
            .child(icon(Icon::Path))
            .child(kit::strong(job.setup.axes.label()))
            .child(small(if self.compact {
                "Черновик · без УП"
            } else {
                "Черновик · без вывода на станок"
            }))
            .child(div().mx(px(3.)).w(px(1.)).h(px(18.)).bg(rgb(kit::LINE)))
            .child(
                div()
                    .id("mill-status")
                    .role(Role::Status)
                    .flex_1()
                    .min_w_0()
                    .whitespace_normal()
                    .text_color(rgb(color))
                    .child(message),
            )
            .when(updating, |bar| bar.child(small("Обновление…")))
            .when(
                total > 0 && !matches!(self.page, Page::Home | Page::Tool | Page::Cut),
                |bar| {
                    let label = if self.page == Page::Mcp {
                        "Замечания"
                    } else {
                        "Главная → Замечания"
                    };
                    bar.child(small(format!("{label} · {total}")).text_color(rgb(kit::WARN)))
                },
            )
    }
}

fn built_status(job: &Job) -> (String, u32) {
    let Some(m) = job.motion else {
        return (
            "Нет данных о движениях. Уберите проходы и постройте заново.".into(),
            kit::BAD,
        );
    };
    let check = if m.fixture_count > 0 {
        format!(
            " · По габаритам проверены зазоры до оснастки (тел: {})",
            m.fixture_count
        )
    } else if job.setup.accessories.plate {
        return (
            "Нет результата проверки оснастки. Проверьте установ.".into(),
            kit::BAD,
        );
    } else {
        String::new()
    };
    (
        format!(
            "{} · Рез XY: {} отр., {:.2} мм, {:.2} с · врезание Z: {:.2} с · не цикл{check}. {PLUNGE_NOTE}",
            job.setup.strategy.label(),
            job.segments,
            job.length_mm,
            job.seconds,
            m.plunge_s
        ),
        kit::TEXT,
    )
}

// Explain known blockers before a click. Job::apply remains authoritative even
// when invoked by Enter, the strategies task or a future command surface.
pub(super) fn build_blocker(job: &Job) -> Option<String> {
    correction(job).map(|(_, reason)| reason)
}

pub(super) fn correction(job: &Job) -> Option<(Page, String)> {
    if let Some(index) = job.plan().blocker() {
        return Some((
            Page::Paths,
            format!(
                "Операция {:03} ждёт расчёта {:03}. Настройки сохранены.",
                (job.plan().active + 1) * 10,
                (index + 1) * 10
            ),
        ));
    }
    if let Some(limit) = limitation(job.setup.axes) {
        return Some((
            Page::Paths,
            format!(
                "{}: {limit}. Осмотр граней — в «Стратегиях». Проходы — только на 3 осях.",
                job.setup.axes.label()
            ),
        ));
    }
    if let Some(body) = job.part.open_body {
        return Some((
            Page::Home,
            format!(
                "Тело {}: незамкнутая оболочка или несогласованные швы. Исправьте модель и откройте снова (Ctrl+O).",
                body.saturating_add(1)
            ),
        ));
    }
    if let Err(reason) = &job.rates {
        return Some((Page::Cut, reason.clone()));
    }
    let Some(face) = job.setup.face.and_then(|ix| job.part.faces.get(ix)) else {
        return Some((
            Page::Home,
            "Выберите верхнюю плоскую грань для построения проходов.".into(),
        ));
    };
    if !face.eligible {
        return Some((
            Page::Home,
            format!(
                "{} Для проходов выберите верхнюю плоскую грань.",
                face.reason
            ),
        ));
    }
    if !tooling::tools()
        .get(job.setup.cut.tool)
        .is_some_and(|tool| tool.flat)
    {
        return Some((
            Page::Tool,
            "Для проходов выберите плоскую концевую фрезу в «Инструменте».".into(),
        ));
    }
    None
}
