//! Native viewer controls from CamCraft design notes and GPUI's public accessibility API.
pub(super) mod icons;
mod panels;
mod ribbon;
mod timeline;

use super::{Action, Desktop, kit, ribbon::Page};
use crate::types::{Mode, Scene, View};
use gpui::{prelude::*, *};
use kit::{BLUE, HOVER, Icon, LINE, MUTED, PRIMARY, SELECTED, SOFT, TEXT, WARN, row, sized_icon};

// A model picture can carry Frame statistics too. Never present those, or
// the transport's pending seek, as the history visible on the canvas.
fn displayed_frame(shown: Option<Scene>, frames: usize) -> Option<usize> {
    shown
        .filter(|s| s.mode == Mode::Preview && s.frame < frames)
        .map(|s| s.frame)
}

#[derive(Clone, Copy)]
struct ViewerLayout {
    compact: bool,
    split_dock: bool,
    split_track: bool,
    scroll_dock: bool,
}

impl ViewerLayout {
    fn new(window_width: f32, compact: bool, page: Page) -> Self {
        // Only agent_panel and its right margin share the footer's width.
        let inset = match page {
            Page::Mcp if compact => 256. + 8.,
            Page::Mcp => 300. + 8.,
            _ => 0.,
        };
        let width = (window_width - inset).max(0.);
        Self {
            compact: compact || width < 1240.,
            split_dock: width < 920.,
            split_track: width < 760.,
            scroll_dock: width < 510.,
        }
    }
}

impl Desktop {
    fn viewer_layout(&self, window: &Window) -> ViewerLayout {
        ViewerLayout::new(
            f32::from(window.viewport_size().width),
            self.compact,
            self.page,
        )
    }

    // All viewer actions share the same activation path, including ribbon tiles.
    fn control_base(
        &self,
        id: &'static str,
        label: &'static str,
        action: Action,
        active: bool,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let name = match action {
            Action::Step(-1) => "Предыдущий кадр",
            Action::Step(1) => "Следующий кадр",
            Action::Seek(0) => "Первый кадр",
            Action::Seek(usize::MAX) => "Конец обработки",
            Action::Zoom(z) if z < 1. => "Отдалить",
            Action::Zoom(_) => "Приблизить",
            Action::View(View::Part) => "Деталь",
            Action::Recording => "Открыть папку записи",
            Action::Properties => "Свойства кадра и параметры записи",
            Action::Speed(0.5) => "0.5×",
            _ => label,
        };
        let button = row()
            .id(id)
            .role(Role::Button)
            .aria_label(name)
            .border_1()
            .border_color(rgba(0))
            .flex_shrink_0()
            .whitespace_nowrap();
        let button = match action {
            Action::Properties => button.aria_toggled(active.into()).aria_expanded(active),
            Action::Browser | Action::Section | Action::Path | Action::Allowance | Action::Tool => {
                button.aria_toggled(active.into())
            }
            Action::Mode(_) | Action::View(_) | Action::Stage(_) | Action::Speed(_) => {
                button.aria_selected(active)
            }
            Action::Seek(usize::MAX) if id == "stage-end" => button.aria_selected(active),
            _ => button,
        };
        if !enabled {
            let reason = match action {
                Action::Recording => "Закройте диалог выбора папки",
                _ if self.error.is_some() => "Ошибка просмотра. Откройте документ повторно",
                _ if self.loading => "Дождитесь загрузки документа",
                _ if self.summary.is_none() => "Откройте модель или запись",
                Action::Properties => "Нет дополнительных свойств",
                _ if self.shown.is_none() => "Дождитесь загрузки кадра",
                _ if self.summary.as_ref().is_some_and(|s| s.frames == 0) => {
                    "Для этого действия нужна запись обработки"
                }
                Action::Stage(_) => "В записи нет такого этапа",
                Action::View(View::Table | View::Machine) => "Модель станка не загружена",
                Action::Tool | Action::Path | Action::Allowance => "Включите предпросмотр",
                _ => "Дождитесь загрузки кадра",
            };
            return button.aria_description(reason).opacity(0.42);
        }
        let accessible_click =
            cx.listener(move |this, _: &(), window, cx| this.act(action, window, cx));
        button
            .cursor_pointer()
            .focusable()
            .tab_index(0)
            .hover(|style| style.bg(rgb(HOVER)))
            .focus(|style| style.border_color(rgb(BLUE)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.act(action, window, cx);
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter" {
                    cx.stop_propagation();
                    this.act(action, window, cx);
                }
            }))
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                accessible_click(&(), window, cx)
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn control(
        &self,
        id: &'static str,
        label: &'static str,
        image: Option<Icon>,
        action: Action,
        active: bool,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let stage = matches!(action, Action::Stage(_) | Action::Seek(_)) && image.is_some();
        let mut button = self
            .control_base(id, label, action, active, enabled, cx)
            .h(px(28.))
            .px(px(6.))
            .gap(px(5.))
            .justify_center()
            .rounded(px(4.))
            .text_size(px(12.))
            .text_color(rgb(if active { SOFT } else { TEXT }))
            .when(active, |d| d.bg(rgb(SELECTED)))
            .when(stage, |d| {
                d.h(px(30.))
                    .gap(px(8.))
                    .justify_start()
                    .w_full()
                    .text_size(px(13.))
                    .child(
                        div()
                            .w(px(2.))
                            .h(px(18.))
                            .rounded(px(1.))
                            .when(active, |bar| bar.bg(rgb(BLUE))),
                    )
            })
            .when(matches!(action, Action::Play), |d| {
                d.w(px(72.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(TEXT))
                    .bg(rgb(PRIMARY))
            });
        if let Some(image) = image {
            button = button.child(sized_icon(image, 16.));
        }
        button.child(label).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Mode, Page, Scene, ViewerLayout, displayed_frame};

    #[test]
    fn telemetry_requires_an_existing_preview_picture_in_this_recording() {
        let mut shown = Scene {
            frame: 15_078,
            mode: Mode::Preview,
            ..Scene::default()
        };
        assert_eq!(displayed_frame(Some(shown), 30_045), Some(15_078));
        assert_eq!(displayed_frame(None, 30_045), None);
        assert_eq!(displayed_frame(Some(shown), 15_078), None);
        assert_eq!(displayed_frame(Some(shown), 0), None);
        shown.mode = Mode::Model;
        assert_eq!(displayed_frame(Some(shown), 30_045), None);
    }

    #[test]
    fn layout_history_keeps_the_transport_visible_beside_mcp() {
        let narrow = ViewerLayout::new(948., true, Page::Home);
        assert!(narrow.compact);
        assert!(!narrow.split_dock && !narrow.split_track);
        let with_context = ViewerLayout::new(948., true, Page::Mcp);
        assert!(with_context.split_dock && with_context.split_track);
        assert!(!with_context.scroll_dock);
        for width in [1280., 1440.] {
            let wide = ViewerLayout::new(width, false, Page::Home);
            assert!(!wide.compact && !wide.split_dock && !wide.split_track);
            assert!(!ViewerLayout::new(width, false, Page::Mcp).split_track);
        }
    }
}
