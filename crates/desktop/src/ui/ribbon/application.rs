//! Document slots and shared file actions from the CamCraft Studio Ribbon brief.
use super::{Desktop, Tab, button, kit};
use gpui::{prelude::*, *};
use kit::{BG, BLUE, Icon, LINE, MUTED, RAISED, WARN, row, sized_icon, small};

#[derive(Clone, Copy)]
enum Quick {
    New,
    Open,
    Save,
    Undo,
    Redo,
}

impl Quick {
    fn info(self) -> (&'static str, Icon, &'static str, &'static str) {
        match self {
            Self::New => ("file-new", Icon::New, "Создать", "Control+N"),
            Self::Open => ("file-open", Icon::Open, "Открыть", "Control+O"),
            Self::Save => ("file-save", Icon::Save, "Сохранить", "Control+S"),
            Self::Undo => ("undo", Icon::Undo, "Отменить", "Control+Z"),
            Self::Redo => ("redo", Icon::Redo, "Повторить", "Control+Y"),
        }
    }

    fn blocked(self, desktop: &Desktop, cx: &App) -> Option<&'static str> {
        if !desktop.can_navigate(cx)
            || (matches!(self, Self::New | Self::Save) && desktop.file_busy(cx))
        {
            return Some("Завершите ввод или действие с файлом");
        }
        if matches!(self, Self::New | Self::Open) {
            return None;
        }
        match desktop.active_tab() {
            Tab::View => Some("В этом режиме доступен только просмотр"),
            Tab::Mill => match &desktop.draft.job {
                None => Some("Откройте деталь для фрезерования"),
                Some(job) if matches!(self, Self::Undo) && !job.can_undo() => {
                    Some("Нет действия для отмены")
                }
                Some(job) if matches!(self, Self::Redo) && !job.can_redo() => {
                    Some("Нет действия для повтора")
                }
                _ => None,
            },
            Tab::Laser if desktop.photon.is_none() => Some("Откройте проект Photon"),
            Tab::Turn if desktop.turn.is_none() => Some("Откройте токарный проект"),
            _ => None,
        }
    }

    fn control(self, desktop: &Desktop, cx: &mut Context<Desktop>) -> Stateful<Div> {
        let (id, icon, title, shortcut) = self.info();
        let button = if let Some(reason) = self.blocked(desktop, cx) {
            row()
                .id(id)
                .role(Role::Button)
                .aria_label(title)
                .aria_description(reason)
                .flex_shrink_0()
                .gap(px(4.))
                .opacity(0.42)
        } else {
            button(id, title, false, cx, move |d, w, c| match self {
                Self::New => d.open_new(w, c),
                Self::Open => d.choose(false, w, c),
                Self::Save => d.save_project(w, c),
                Self::Undo | Self::Redo => d.history(matches!(self, Self::Redo), w, c),
            })
            .aria_keyshortcuts(shortcut)
            .bg(transparent_black())
        };
        let labeled = !desktop.compact && !matches!(self, Self::Undo | Self::Redo);
        button
            .px(px(6.))
            .h(px(26.))
            .text_size(px(12.))
            .whitespace_nowrap()
            .child(sized_icon(icon, 17.))
            .when(labeled, |b| b.child(title))
    }
}

impl Desktop {
    pub(in crate::ui) fn application_bar(&self, cx: &mut Context<Self>) -> Div {
        let mut quick = row()
            .id("project-actions")
            .role(Role::Group)
            .aria_label("Файл и правка")
            .gap(px(2.))
            .flex_shrink_0();
        for action in [
            Quick::New,
            Quick::Open,
            Quick::Save,
            Quick::Undo,
            Quick::Redo,
        ] {
            quick = quick.child(action.control(self, cx));
        }
        let help_open = if self.laser_active {
            self.photon.as_ref().is_some_and(|p| p.read(cx).help_open())
        } else {
            self.help_open
        };
        row()
            .h(px(34.))
            .flex_shrink_0()
            .px(px(9.))
            .gap(px(7.))
            .bg(rgb(BG))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(sized_icon(Icon::Brand, 21.))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("CamCraft"),
            )
            .child(div().w(px(1.)).h(px(18.)).bg(rgb(LINE)))
            .child(quick)
            .child(self.document_tabs(cx))
            .child(
                row()
                    .gap(px(6.))
                    .flex_shrink_0()
                    .child(div().size(px(5.)).rounded_full().bg(rgb(MUTED)))
                    .child(small("Офлайн")),
            )
            .child(
                button(
                    "workbench-help",
                    "Клавиши рабочего пространства",
                    help_open,
                    cx,
                    Self::workbench_help,
                )
                .aria_expanded(help_open)
                .aria_keyshortcuts("F1")
                .h(px(24.))
                .text_size(px(12.))
                .child(if self.compact {
                    "F1"
                } else {
                    "Клавиши · F1"
                }),
            )
    }

    fn document_tabs(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let current = self.active_tab();
        let mut tabs = row()
            .id("workspaces")
            .role(Role::TabList)
            .aria_label("Проекты · Ctrl+Tab")
            .gap(px(3.))
            .min_w_0()
            .flex_1()
            .overflow_x_scroll();
        for tab in Tab::ALL {
            let (id, label, glyph) = tab.info();
            let active = tab == current;
            let dirty = if active {
                self.current_dirty(cx)
            } else {
                match tab {
                    Tab::Mill => self.mill_dirty(),
                    Tab::Laser => self.photon.as_ref().is_some_and(|p| p.read(cx).dirty()),
                    Tab::Turn => self.turn_dirty(),
                    Tab::View => false,
                }
            };
            let title = if active {
                tab_title(&self.current_name(cx))
            } else {
                label.to_owned()
            };
            let mut name = if active {
                format!("{label}: {title}")
            } else {
                title.clone()
            };
            if dirty {
                name.push_str(", есть несохранённые изменения");
            }
            tabs = tabs.child(
                button(id, name, active, cx, move |d, w, c| {
                    d.switch_workspace(tab, w, c)
                })
                .role(Role::Tab)
                .aria_selected(active)
                .h(px(26.))
                .gap(px(6.))
                .px(px(if self.compact { 6. } else { 8. }))
                .text_size(px(12.5))
                .when(!active, |t| t.bg(transparent_black()))
                .when(active, |t| {
                    t.flex_1()
                        .min_w(px(112.))
                        .max_w(px(272.))
                        .justify_start()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(rgb(RAISED))
                        .relative()
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left(px(5.))
                                .right(px(5.))
                                .h(px(2.))
                                .bg(rgb(BLUE)),
                        )
                })
                .child(sized_icon(glyph, 16.))
                .child(div().min_w_0().truncate().child(title))
                .when(dirty, |t| {
                    t.child(
                        div()
                            .size(px(6.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(WARN)),
                    )
                }),
            );
        }
        tabs
    }
}

// Imported names must not turn the title strip into an unbounded text block.
fn tab_title(input: &str) -> String {
    let mut chars = input.trim().chars();
    let mut name: String = chars
        .by_ref()
        .take(128)
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect();
    if chars.next().is_some() {
        name.push('…');
    }
    if name.is_empty() {
        "Без названия".into()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::tab_title;

    #[test]
    fn imported_project_titles_are_single_line_and_truncate_by_character() {
        assert_eq!(tab_title(" \n "), "Без названия");
        assert_eq!(tab_title(" Корпус\nØ35  "), "Корпус Ø35");
        assert_eq!(tab_title("A\u{2028}B"), "A B");
        let name = "В".repeat(128);
        assert_eq!(tab_title(&name), name);
        assert_eq!(tab_title(&format!("{name}ф")), format!("{name}…"));
    }
}
