//! Shared workbench chrome based on CamCraft Studio design notes and GPUI's public API.
use super::{Desktop, agent, kit, ribbon::Page, sessions::Tab, workspace::button};
use gpui::{prelude::*, *};
use kit::{HEAD, LINE, col, row, small};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Step<A> {
    stage: &'static str,
    hint: &'static str,
    pub(super) label: &'static str,
    pub(super) action: A,
}

impl<A> Step<A> {
    pub(super) fn new(
        stage: &'static str,
        hint: &'static str,
        label: &'static str,
        action: A,
    ) -> Self {
        Self {
            stage,
            hint,
            label,
            action,
        }
    }

    pub(super) fn strip(&self, button: Option<Stateful<Div>>) -> Div {
        row()
            .w_full()
            .min_w_0()
            .min_h(px(36.))
            .flex_shrink_0()
            .px(px(12.))
            .py(px(2.))
            .gap(px(12.))
            .bg(rgb(HEAD))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(
                kit::strong(self.stage)
                    .flex_shrink_0()
                    .text_color(rgb(kit::SOFT)),
            )
            .child(small(self.hint).flex_1().min_w_0().whitespace_normal())
            .when_some(button, |row, button| {
                row.child(
                    button
                        .aria_description(self.hint)
                        .bg(rgb(kit::PRIMARY))
                        .border_1()
                        .border_color(rgb(kit::BLUE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .px(px(12.))
                        .child(self.label),
                )
            })
    }
}

impl Desktop {
    pub(super) fn switcher(&self, cx: &mut Context<Self>) -> Div {
        col()
            .w_full()
            .flex_shrink_0()
            .child(self.application_bar(cx))
            .child(self.task_ribbon(cx))
    }

    pub(super) fn workspace_notice(&self, cx: &mut Context<Self>) -> Option<Div> {
        let notice = self.notice.as_deref()?;
        if self.page == Page::Mcp
            && (notice.starts_with(agent::SAVED) || notice.starts_with(agent::FAILED))
        {
            return None;
        }
        Some(
            row()
                .flex_shrink_0()
                .px(px(8.))
                .gap(px(8.))
                .bg(rgb(HEAD))
                .child(small(notice.to_owned()).flex_1().min_w_0())
                .child(
                    button(
                        "dismiss-notice",
                        "Закрыть сообщение",
                        false,
                        cx,
                        |this, _, cx| {
                            this.notice = None;
                            cx.notify();
                        },
                    )
                    .child("Закрыть"),
                ),
        )
    }

    pub(super) fn spatial_body(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut body = col().flex_1().overflow_hidden();
        let current = !(self.inspecting_stock() && self.error.is_some())
            && self
                .shown
                .is_some_and(|s| s.overlay_revision == self.scene.overlay_revision);
        let viewport = self
            .viewport(cx)
            .when(current, |v| {
                v.children(self.image.clone().map(|image| {
                    img(image)
                        .object_fit(ObjectFit::Fill)
                        .absolute()
                        .size_full()
                }))
            })
            .when(
                self.error.is_some() || (!current && self.draft.job.is_none()),
                |v| v.child(self.message()),
            );
        if let Some(job) = &self.draft.job {
            return body
                .when(self.help_open, |body| body.child(self.shortcut_help(cx)))
                .child(self.mill_extra(job, cx))
                .children(self.stock_comparison_strip())
                .child(self.mill_body(job, viewport, window, cx))
                .child(self.mill_footer(job));
        }
        body = body
            .child(self.header(window, cx))
            .when(self.active_tab() == Tab::View, |body| {
                body.child(self.guidance(cx))
            })
            .when(self.help_open, |body| body.child(self.shortcut_help(cx)))
            .child(self.chrome_panels(viewport, cx));
        if let Some(summary) = self.summary.as_ref().filter(|s| {
            s.frames == 0
                && !s.notes.is_empty()
                && (!self.properties || self.page == Page::Mcp || self.error.is_some() || !current)
        }) {
            body = body.child(
                div()
                    .id("model-notes")
                    .max_h(px(74.))
                    .overflow_y_scroll()
                    .bg(rgb(HEAD))
                    .text_color(rgb(kit::WARN))
                    .px(px(12.))
                    .py(px(4.))
                    .child(summary.notes.join("\n")),
            );
        }
        body.child(self.chrome_footer(window, cx))
    }

    pub(super) fn workbench_help(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.laser_active {
            if let Some(pane) = &self.photon {
                pane.update(cx, |p, c| p.toggle_help(w, c));
            }
        } else {
            self.help_open = !self.help_open;
            w.focus(&self.focus, cx);
            cx.notify();
        }
    }

    pub(super) fn shell_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog || self.pending.is_some() || self.wizard.is_some() {
            return;
        }
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let tab = self.active_tab();
        let editing = match tab {
            Tab::Mill => self.draft.editing(),
            Tab::Laser => self
                .photon
                .as_ref()
                .is_none_or(|p| !p.read(cx).allows_navigation()),
            Tab::View | Tab::Turn => false,
        };
        if !modifiers.modified() {
            if matches!(key, "f1" | "F1") || (key == "escape" && self.help_open && !editing) {
                if !event.is_held {
                    self.workbench_help(window, cx);
                }
                cx.stop_propagation();
                return;
            }
            if key == "escape" && self.page == Page::Mcp && !editing {
                self.select_page(Page::Home, window, cx);
                cx.stop_propagation();
                return;
            }
            // GPUI activates the focused control on key release. Do not build
            // a toolpath or start playback on the corresponding key down.
            if !editing && matches!(key, "enter" | "space" | " ") && !self.focus.is_focused(window)
            {
                return;
            }
        }
        if key == "tab" && !modifiers.control && !modifiers.platform && !modifiers.alt && !editing {
            if modifiers.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            cx.stop_propagation();
            return;
        }
        // The laser pane consumes its own shortcuts. When focus sits in the
        // common chrome, route undo to the active editor, never a parked part.
        if matches!(tab, Tab::Turn | Tab::Laser) {
            if !editing
                && (modifiers.control || modifiers.platform)
                && matches!(key, "z" | "я" | "y" | "н")
            {
                self.history(modifiers.shift || matches!(key, "y" | "н"), window, cx);
                cx.stop_propagation();
            }
            return;
        }
        self.key(event, window, cx);
    }

    pub(super) fn shortcut_help(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let tab = self.active_tab();
        let history = tab == Tab::View && self.summary.as_ref().is_some_and(|s| s.frames > 0);
        col()
            .id("workbench-shortcuts")
            .role(Role::Group)
            .aria_label("Первые шаги и клавиши")
            .flex_shrink_0()
            .max_h(px(204.))
            .overflow_y_scroll()
            .border_b_1()
            .border_color(rgb(LINE))
            .bg(rgb(HEAD))
            .px(px(12.))
            .py(px(4.))
            .gap(px(2.))
            .child(
                row()
                    .child(kit::strong(format!("Как начать · {}", tab.info().1)).text_color(rgb(kit::SOFT)))
                    .child(div().flex_1())
                    .child(
                        button("close-help", "Закрыть подсказку", false, cx, Self::workbench_help)
                            .aria_keyshortcuts("F1")
                            .h(px(22.))
                            .child("Закрыть · F1"),
                    ),
            )
            .children(workflow(tab).iter().map(|&line| small(line).text_color(rgb(kit::TEXT))))
            .child(small("Ctrl+N — создать · Ctrl+O — открыть · Ctrl+Tab / Ctrl+Shift+Tab — сменить проект · Tab / Shift+Tab — фокус"))
            .when(tab != Tab::View, |help| {
                help.child(small("Ctrl+S — копия · Ctrl+Z / Ctrl+Y — отмена / повтор · F8 — пример · F9 — Photon · F10 — вернуться в 3D"))
            })
            .when(tab != Tab::Turn, |help| {
                help.child(small("ЛКМ — вращение · СКМ / ПКМ — сдвиг · Колесо — масштаб · F — вписать · 1–4 — виды детали"))
            })
            .when(tab == Tab::Mill, |help| {
                let entry = if self.draft.job.as_ref().is_some_and(|job| job.plan().active > 0) {
                    "вход"
                } else {
                    "брусок"
                };
                help.child(small("Ctrl+D — копия в конец · Ctrl+↑ / ↓ — выбор операции · Ctrl+Shift+↑ / ↓ — переместить · Ctrl+Delete — удалить"))
                    .child(small("↑ / ↓ — грани вне «Съёма» · [ / ] — инструмент · B — сборка · Enter — построить или принять ввод · Esc — отменить"))
                    .child(small(format!("Съём · ← / → или ↑ / ↓ — ход · Home — {entry} · End — итог · ½ — середина маршрута")))
                    .child(small("Карта ΔZ — сравнить верх с моделью · ↻ — сменить порог цвета: 0,05 → 0,10 → 0,01 мм"))
                    .child(small("Операции цепочки только +Z · ap и оснастка общие: их изменение сбросит все пути · расчёт не УП и не для станка"))
            })
            .when(history, |help| {
                help.child(small("Пробел — пуск / пауза · ← / → — кадр · Home / End — начало / конец · 7 / 8 — модель / предпросмотр"))
            })
            .when(tab == Tab::View, |help| {
                help.child(small("F8 — пример · F9 — Photon · F10 — вернуться в 3D"))
            })
    }
}

fn workflow(tab: Tab) -> &'static [&'static str] {
    match tab {
        Tab::Mill => &[
            "1. Ctrl+N → Фрезерование → 3 оси → Учебная плита → Создать. На своей модели выберите верхнюю плоскую грань.",
            "2. Инструмент → плоская концевая фреза и патрон. Режимы → подача и шаг. Стратегии → Построить.",
            "3. Сверьте входы по Z и оснастку. Съём → Итог показывает оценку остатка. Полной проверки столкновений нет.",
            "4 оси, 3+2 и 5 осей — анализ, без генератора проходов. Для 5 осей нет расчёта ориентации в резе и RTCP.",
            "Обзор IRONMAC: новый проект «5 осей» → Постпроцессор → HNC-848-D. Смена профиля сбросит настройки поста.",
        ],
        Tab::Turn => &[
            "1. На «Главной» задайте размеры вала и шейки кнопками −/+. X — диаметр, Z0 — чистый торец.",
            "2. Заготовка → пруток и зажим. Резец → радиус и зазор. Режимы → обороты и подачи в мм/об.",
            "3. Сравните циклы на эскизе XZ и проверьте профиль поста. Съём и столкновения не проверяются, УП не выдаётся.",
        ],
        Tab::View => &[
            "1. Откройте папку записи или нажмите Ctrl+O для posted.json. Шкала кадров не связана с черновиком обработки.",
            "2. Запустите просмотр, поставьте на паузу и пройдите нужный участок по кадрам. Править проект здесь нельзя.",
        ],
        Tab::Laser => &[], // Photon owns its help and input focus.
    }
}
