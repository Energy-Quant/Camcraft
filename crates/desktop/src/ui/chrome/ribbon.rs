//! Grouped CamCraft viewer commands and camera presets from the desktop design notes.
use super::*;

type Command = (&'static str, &'static str, Icon, Action, bool, bool);

impl Desktop {
    pub(in crate::ui) fn header(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.page == Page::Mcp {
            return kit::ribbon()
                .id("history-mcp")
                .role(Role::Group)
                .aria_label("MCP · Контекст просмотра")
                .px(px(16.))
                .gap(px(12.))
                .child(sized_icon(Icon::Agent, 26.))
                .child(
                    kit::col()
                        .gap(px(4.))
                        .child(kit::strong("MCP · Контекст просмотра"))
                        .child(kit::small(
                            "Сохраните снимок на панели справа. Агент прочитает только этот файл.",
                        ))
                        .child(kit::small("Без изменения проекта и управления станком.")),
                )
                .into_any_element();
        }

        let compact = self.viewer_layout(window).compact;
        let summary = self
            .summary
            .as_ref()
            .filter(|_| self.error.is_none() && !self.loading);
        let ready = summary.is_some();
        let history = summary.is_some_and(|s| s.frames > 0);
        let preview = history && self.scene.mode == Mode::Preview;
        let machine = history && summary.is_some_and(|s| s.has_machine);
        let details = summary.filter(|s| {
            !s.notes.is_empty()
                || s.pitch.is_some()
                || s.cutter.is_some()
                || (compact
                    && displayed_frame(self.shown, s.frames).is_some()
                    && self.stats.is_some())
        });
        let expanded = self.properties && details.is_some();
        let mut group = |name, promoted: bool, commands: &[Command]| {
            let mut items = kit::tiles();
            if promoted {
                for &(id, label, glyph, action, active, enabled) in commands {
                    let width = if action == Action::Mode(Mode::Preview) {
                        102.
                    } else {
                        66.
                    };
                    let base = self.control_base(id, label, action, active, enabled, cx);
                    items = items.child(kit::tile(base, glyph, label, width, active));
                }
            } else {
                for column in commands.chunks(2) {
                    let mut pair = kit::col().gap(px(2.)).flex_shrink_0();
                    for &(id, label, glyph, action, active, enabled) in column {
                        pair = pair.child(self.control(
                            id,
                            label,
                            (!compact).then_some(glyph),
                            action,
                            active,
                            enabled,
                            cx,
                        ));
                    }
                    items = items.child(pair);
                }
            }
            kit::group(name, items)
        };

        // The application bar already opens files. Only the recording folder
        // picker belongs here; the shell also owns the single row of task tabs.
        let mut strip = kit::ribbon()
            .id("commands")
            .role(Role::Group)
            .aria_label("Просмотр записи")
            .overflow_x_scroll()
            .child(group(
                "Открыть",
                true,
                &[(
                    "recording",
                    "Запись…",
                    Icon::Record,
                    Action::Recording,
                    false,
                    !self.dialog,
                )],
            ))
            .child(group(
                "Режим",
                !compact,
                &[
                    (
                        "mode-model",
                        "Модель",
                        Icon::Cube,
                        Action::Mode(Mode::Model),
                        ready && self.scene.mode == Mode::Model,
                        ready,
                    ),
                    (
                        "mode-preview",
                        "Предпросмотр",
                        Icon::Moves,
                        Action::Mode(Mode::Preview),
                        preview,
                        history,
                    ),
                ],
            ))
            .child(group(
                "Отображение",
                false,
                &[
                    (
                        "section",
                        "Сечение",
                        Icon::Section,
                        Action::Section,
                        history && self.scene.section,
                        history,
                    ),
                    (
                        "allowance",
                        "Припуск",
                        Icon::Stock,
                        Action::Allowance,
                        preview && self.scene.allowance,
                        preview,
                    ),
                    (
                        "tool",
                        "Инструмент",
                        Icon::Tool,
                        Action::Tool,
                        preview && self.scene.tool,
                        preview,
                    ),
                    (
                        "path",
                        "Траектория",
                        Icon::Path,
                        Action::Path,
                        preview && self.scene.path,
                        preview,
                    ),
                ],
            ))
            .child(group(
                if history && !machine {
                    "Нет станка"
                } else {
                    "Осмотр"
                },
                false,
                &[
                    (
                        "view-table",
                        "Стол",
                        Icon::Table,
                        Action::View(View::Table),
                        machine && self.scene.view == View::Table,
                        machine,
                    ),
                    (
                        "view-machine",
                        "Станок",
                        Icon::Machine,
                        Action::View(View::Machine),
                        machine && self.scene.view == View::Machine,
                        machine,
                    ),
                ],
            ))
            .child(group(
                "Панели",
                false,
                &[
                    (
                        "browser",
                        "Браузер",
                        Icon::Browser,
                        Action::Browser,
                        self.browser && ready,
                        ready,
                    ),
                    (
                        "properties",
                        if expanded {
                            "Свойства ▴"
                        } else {
                            "Свойства ▾"
                        },
                        Icon::Inspector,
                        Action::Properties,
                        expanded,
                        details.is_some(),
                    ),
                ],
            ));
        if let Some(summary) = summary {
            strip = strip.child(self.frame_groups(summary, compact));
        }
        let mut header = kit::col().flex_shrink_0().child(strip);
        if let Some(summary) = details.filter(|_| self.properties) {
            header = header.child(self.frame_details(summary, compact));
        }
        header.into_any_element()
    }

    // In the footer's layout flow, outside the measured camera surface.
    pub(super) fn camera_dock(&self, cx: &mut Context<Self>) -> Div {
        let ready = self.shown.is_some() && self.error.is_none() && !self.loading;
        let mut dock = kit::dock()
            .flex_shrink_0()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
        for (id, label, view) in [
            ("view-part", "3D", View::Part),
            ("view-top", "Сверху", View::Top),
            ("view-front", "Спереди", View::Front),
            ("view-right", "Справа", View::Right),
        ] {
            let preset = self.scene.view == view && self.scene.yaw == 0. && self.scene.pitch == 0.;
            dock = dock.child(self.control(
                id,
                label,
                None,
                Action::View(view),
                ready && preset,
                ready,
                cx,
            ));
        }
        let zoom = self
            .shown
            .map_or_else(|| "—".into(), |s| format!("{:.0} %", s.zoom * 100.));
        dock.child(div().w(px(1.)).h(px(18.)).bg(rgb(LINE)))
            .child(self.control(
                "zoom-out",
                "−",
                None,
                Action::Zoom(1. / 1.2),
                false,
                ready,
                cx,
            ))
            .child(
                kit::small(zoom)
                    .min_w(px(50.))
                    .text_center()
                    .whitespace_nowrap(),
            )
            .child(self.control("zoom-in", "+", None, Action::Zoom(1.2), false, ready, cx))
            .child(self.control(
                "fit",
                "Вписать",
                Some(Icon::Fit),
                Action::Fit,
                false,
                ready,
                cx,
            ))
    }
}
