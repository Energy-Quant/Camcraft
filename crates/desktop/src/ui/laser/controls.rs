//! Shared Photon ribbon and accessible GPUI controls from the CamCraft desktop brief.
use super::*;

pub(super) fn color(mode: Mode) -> u32 {
    match mode {
        Mode::Cut => 0xff9185,
        Mode::Engrave => 0x69d7c6,
        Mode::Fill => 0x80b9ff,
        Mode::Raster => WARN,
    }
}

pub(super) fn control(
    id: impl Into<SharedString>,
    name: impl Into<SharedString>,
    cmd: Cmd,
    enabled: bool,
    cx: &mut Context<LaserPane>,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let name: SharedString = name.into();
    let base = row()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .rounded(px(4.))
        .border_1()
        .border_color(transparent_black())
        .h(px(28.))
        .flex_shrink_0()
        .px(px(7.))
        .justify_center()
        .whitespace_nowrap()
        .bg(rgb(RAISED));
    if !enabled {
        return base
            .opacity(0.48)
            .aria_description("Недоступно в текущем состоянии");
    }
    let activate = cx.listener(move |pane, _: &(), window, cx| pane.act(cmd, window, cx));
    base.cursor_pointer()
        .focusable()
        .tab_index(0)
        .focus_visible(|s| {
            s.shadow(vec![gpui::BoxShadow {
                color: rgb(BLUE).into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: true,
            }])
        })
        .hover(|s| s.bg(rgb(HOVER)))
        .on_click(cx.listener(move |pane, _, window, cx| {
            cx.stop_propagation();
            pane.act(cmd, window, cx);
        }))
        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
            activate(&(), window, cx)
        })
}

pub(super) fn button(
    id: &'static str,
    label: &'static str,
    cmd: Cmd,
    cx: &mut Context<LaserPane>,
) -> Stateful<Div> {
    control(id, label, cmd, true, cx).child(label)
}

pub(super) fn pair() -> Div {
    col().flex_shrink_0().gap(px(3.))
}

pub(super) fn help() -> Stateful<Div> {
    col().id("photon-help").role(Role::Group).aria_label("Как начать в Photon")
        .mx(px(8.)).px_3().py_2().bg(rgb(HEAD))
        .flex_shrink_0().max_h(px(174.)).overflow_y_scroll().text_size(px(12.))
        .child(strong("Как начать · Photon").text_color(rgb(SOFT)))
        .child("1. Операции → добавьте фигуру или импортируйте SVG / PNG на пустой лист. Штриховке нужен замкнутый контур.")
        .child("2. Параметры → нажмите на число, задайте скорость, мощность, проходы. Enter — принять, Esc — отменить.")
        .child("3. Постпроцессор → сверьте поле и замечания. GRBL: проверьте $30. Ruida: только вектор. Ctrl+S — копия .photon, без отправки.")
        .child(small("↑ ↓ / Tab — выбор · Shift+↑ ↓ — порядок · Пробел — вкл/выкл · 1 / 2 / 3 — контур / рез / штриховка"))
        .child(small("I — параметры · 4 / 5 / 6 — скорость / мощность / проходы · 7 / 8 — шаг / угол · G / R — GRBL / Ruida"))
        .child(small("ЛКМ — выбор штриха · ПКМ — сдвиг · колесо — масштаб · F — вписать · T — холостые ходы · B — браузер"))
        .child(small("Ctrl+N / O — создать / открыть · Ctrl+Z / Y — отмена / повтор · Ctrl+Tab — проект · F6 — фокус команд · F1 — закрыть"))
}

impl LaserPane {
    pub(in crate::ui) fn cancel_replacement(&mut self, cx: &mut Context<Self>) {
        if self.pending.take().is_some() {
            cx.notify();
        }
    }

    pub(in crate::ui) fn allows_navigation(&self) -> bool {
        self.can_edit()
    }

    pub(super) fn confirmation(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let pending = self.pending.as_ref()?;
        let name = pending
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Пример".into());
        Some(
            row()
                .id("photon-confirm")
                .role(Role::AlertDialog)
                .aria_label("Заменить задание Photon?")
                .bg(rgb(HEAD))
                .mx(px(8.))
                .gap(px(8.))
                .px_3()
                .py_2()
                .flex_shrink_0()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(WARN))
                        .child(format!("Отбросить правки и открыть «{name}»?")),
                )
                .child(
                    button("photon-keep", "Оставить проект", Cmd::Cancel, cx)
                        .track_focus(&self.keep)
                        .aria_keyshortcuts("Escape")
                        .bg(rgb(SELECTED)),
                )
                .child(
                    button("photon-replace", "Отбросить правки", Cmd::Replace, cx)
                        .track_focus(&self.discard),
                ),
        )
    }

    pub(super) fn toolbar(&self, compact: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        // Separate scroll positions keep the active field visible even when
        // editing started by keyboard from the far end of another page.
        let (id, groups) = match (&self.edit, self.page, &self.job) {
            (Some(edit), _, _) => ("photon-input", self.edit_bar(edit, cx)),
            (_, Page::Mcp, _) => ("photon-mcp", self.mcp_bar(cx)),
            (_, Page::Post, Some(job)) => ("photon-post", self.post_bar(job, cx)),
            (_, Page::Cut, Some(job)) => ("photon-cut-options", self.cut_bar(job, compact, cx)),
            _ => ("photon-home", self.home_bar(compact, cx)),
        };
        kit::ribbon()
            .id(id)
            .w_full()
            .overflow_x_scroll()
            .child(groups.flex_shrink_0().text_size(px(12.)))
    }

    fn mcp_bar(&self, cx: &mut Context<Self>) -> Div {
        row()
            .child(kit::group(
                "MCP · Photon",
                row().gap(px(10.)).child(kit::icon(Icon::Agent)).child(
                    pair()
                        .child(strong("Локальный контекст задания"))
                        .child(small("Только чтение · без управления лазером")),
                ),
            ))
            .child(kit::group(
                "Задание",
                row().child(
                    control(
                        "photon-mcp-exit",
                        "К заданию Photon",
                        Cmd::Page(Page::Home),
                        self.can_edit(),
                        cx,
                    )
                    .child("К заданию"),
                ),
            ))
    }
}
