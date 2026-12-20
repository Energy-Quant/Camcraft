//! Task navigation from the CamCraft Ribbon brief and the public docked CAD layout guide.
mod application;

use super::{Action, Desktop, kit, post::review::machine_view, sessions::Tab, workspace::button};
use crate::{post::Process, types::View};
use gpui::{prelude::*, *};
use kit::{BLUE, HEAD, Icon, LINE, PANEL, SOFT, col, row, sized_icon, small, strong};

const TASK_HEIGHT: f32 = 30.;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Home,
    Tool,
    Cut,
    Fixture,
    Paths,
    Stock,
    Construct,
    Post,
    Mcp,
}

// The visible tasks are also the allow-list for navigation. A recording has
// neither editable operations nor a post, even if a parked job has both.
fn tasks(tab: Tab) -> &'static [(Page, &'static str)] {
    use Page::*;
    match tab {
        Tab::Mill => &[
            (Home, "Главная"),
            (Tool, "Инструмент"),
            (Cut, "Режимы"),
            (Fixture, "Оснастка"),
            (Paths, "Стратегии"),
            (Stock, "Съём"),
            (Construct, "Построения"),
            (Post, "Постпроцессор"),
            (Mcp, "MCP"),
        ],
        Tab::Turn => &[
            (Home, "Главная"),
            (Tool, "Резец"),
            (Cut, "Режимы"),
            (Fixture, "Заготовка"),
            (Paths, "Циклы"),
            (Post, "Постпроцессор"),
            (Mcp, "MCP"),
        ],
        Tab::Laser => &[
            (Home, "Операции"),
            (Cut, "Параметры"),
            (Post, "Постпроцессор"),
            (Mcp, "MCP"),
        ],
        Tab::View => &[(Home, "Вид и кадры"), (Mcp, "MCP")],
    }
}

impl Desktop {
    fn missing_project(&self, tab: Tab, page: Page) -> bool {
        if matches!(page, Page::Home | Page::Mcp) {
            return false;
        }
        match tab {
            Tab::Mill => self.draft.job.is_none(),
            Tab::Turn => self.turn.is_none(),
            Tab::Laser => self.photon.is_none(),
            Tab::View => true,
        }
    }

    pub(super) fn select_page(&mut self, page: Page, w: &mut Window, cx: &mut Context<Self>) {
        let tab = self.active_tab();
        if self.dialog
            || self.pending.is_some()
            || self.wizard.is_some()
            || !tasks(tab).iter().any(|&(p, _)| p == page)
            || self.missing_project(tab, page)
        {
            return;
        }
        if tab == Tab::Laser {
            let Some(pane) = &self.photon else {
                return;
            };
            // Photon owns its input validation, refusal message and focus.
            // Mirror the accepted page, never the attempted transition.
            self.page = pane.update(cx, |p, c| {
                p.set_page(page, w, c);
                p.current_page()
            });
        } else {
            w.focus(&self.focus, cx);
            if tab == Tab::Mill && self.draft.editing() {
                self.run_edit_notice(cx);
                return;
            }
            let stock_change = self.page != page
                && tab == Tab::Mill
                && (self.page == Page::Stock || page == Page::Stock);
            if stock_change && self.page == Page::Stock {
                self.discard_stock();
            }
            if !matches!(page, Page::Post | Page::Paths)
                && machine_view(self.scene.view)
                && self.hnc_ready()
            {
                self.act(Action::View(View::Part), w, cx);
            }
            if tab == Tab::Mill && self.page != page {
                self.draft.pending_op = None;
            }
            match tab {
                Tab::Mill if page != Page::Mcp => self.draft.ribbon_page = page,
                Tab::Turn if page != Page::Mcp => self.turn_page = page,
                _ => {}
            }
            self.page = page;
            if stock_change {
                if page == Page::Stock {
                    self.refresh_stock(w, cx);
                }
                self.submit();
            }
        }
        cx.notify();
    }

    pub(super) fn task_ribbon(&self, cx: &mut Context<Self>) -> Div {
        let tab = self.active_tab();
        let controls = self.ribbon_controls(tab, cx);
        // Give narrow command strips the full width. Photon and the viewer
        // render their own strip immediately after this header in all layouts.
        let tall = controls.is_some() && !self.compact;
        let mut tabs = row()
            .id("ribbon-tasks")
            .role(Role::TabList)
            .aria_label("Задачи проекта")
            .flex_1()
            .min_w_0()
            .h_full()
            .px(px(5.))
            .gap(px(2.))
            .overflow_x_scroll();
        for &(page, title) in tasks(tab) {
            let active = self.page == page;
            let id = ("task-page", page as usize);
            let task = if self.missing_project(tab, page) {
                row()
                    .id(id)
                    .aria_label(title)
                    .aria_description("Создайте или откройте проект")
                    .whitespace_nowrap()
                    .flex_shrink_0()
                    .gap(px(4.))
                    .opacity(0.48)
            } else {
                button(id, title, active, cx, move |d, w, c| {
                    d.select_page(page, w, c)
                })
            };
            tabs = tabs.child(
                task.role(Role::Tab)
                    .aria_selected(active)
                    .h(px(23.))
                    .px(px(if self.compact { 7. } else { 12. }))
                    .when(self.compact && tab == Tab::Mill, |t| {
                        t.px(px(5.)).text_size(px(12.))
                    })
                    .when(!active, |t| t.bg(transparent_black()))
                    .when(active, |t| t.font_weight(FontWeight::SEMIBOLD))
                    .when(page == Page::Post, |t| t.child(sized_icon(Icon::Post, 15.)))
                    .when(page == Page::Mcp, |t| t.child(sized_icon(Icon::Agent, 15.)))
                    .child(title),
            );
        }
        let header = row()
            .h(px(TASK_HEIGHT))
            .flex_shrink_0()
            .bg(rgb(HEAD))
            .border_b_1()
            .border_color(rgb(LINE))
            .when(!tall, |h| h.child(process_tile(tab, false)))
            .child(tabs);
        let mut body = col().flex_1().child(header);
        if let Some(commands) = controls {
            let strip = if tab == Tab::Mill {
                "mill-commands"
            } else {
                "turn-commands"
            };
            body = body.child(
                kit::ribbon()
                    .id((strip, self.page as usize))
                    .role(Role::Group)
                    .aria_label("Команды текущей задачи")
                    .overflow_x_scroll()
                    .child(commands.flex_shrink_0()),
            );
        }
        row()
            .w_full()
            .flex_shrink_0()
            .when(tall, |r| r.child(process_tile(tab, true)))
            .child(body)
    }

    fn ribbon_controls(&self, tab: Tab, cx: &mut Context<Self>) -> Option<Div> {
        match tab {
            Tab::Laser | Tab::View => None,
            Tab::Mill => {
                // Until a part is loaded, spatial_body supplies the same
                // viewer strip for the empty/error state as for a recording.
                let job = self.draft.job.as_ref()?;
                Some(match self.page {
                    Page::Fixture | Page::Construct => {
                        self.accessories_bar(job, self.page == Page::Construct, cx)
                    }
                    Page::Paths => self.strategies_bar(job, cx),
                    Page::Stock => self.stock_bar(job, cx),
                    Page::Post => super::post::profile_bar(
                        job.setup.profile,
                        Process::Mill(job.setup.axes),
                        self,
                        cx,
                    ),
                    Page::Mcp => context_bar(cx),
                    Page::Home | Page::Tool | Page::Cut => self.milling_bar(job, cx),
                })
            }
            Tab::Turn => Some(match (self.page, &self.turn) {
                (Page::Mcp, _) => context_bar(cx),
                (Page::Post, Some(job)) => {
                    super::post::profile_bar(job.setup.profile, Process::Turn, self, cx)
                }
                _ => self.turning_bar(cx),
            }),
        }
    }
}

fn process_tile(tab: Tab, tall: bool) -> Stateful<Div> {
    let (_, label, glyph) = tab.info();
    let tile = row()
        .id("project-process")
        .role(Role::Group)
        .aria_label(format!("Процесс: {label}"))
        .flex_shrink_0()
        .justify_center()
        .items_center()
        .whitespace_nowrap()
        .gap(px(5.))
        .rounded(px(0.))
        .border_r_1()
        .border_color(rgb(LINE))
        .text_color(rgb(SOFT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(12.));
    if tall {
        tile.flex_col()
            .w(px(104.))
            .h(px(TASK_HEIGHT + kit::RIBBON_HEIGHT))
            .p_0()
            .gap(px(6.))
            .bg(rgb(PANEL))
            .border_b_1()
            .relative()
            .child(div().absolute().top_0().w_full().h(px(3.)).bg(rgb(BLUE)))
            .child(sized_icon(glyph, 28.))
            .child(label)
    } else {
        tile.h(px(TASK_HEIGHT - 1.))
            .px(px(10.))
            .bg(rgb(PANEL))
            .child(sized_icon(glyph, 17.))
            .child(label)
    }
}

fn context_bar(cx: &mut Context<Desktop>) -> Div {
    row()
        .px(px(14.))
        .gap(px(14.))
        .child(sized_icon(Icon::Agent, 26.))
        .child(
            col()
                .gap(px(3.))
                .child(strong("Локальный контекст MCP"))
                .child(small(
                    "Сохраните снимок справа. Там же указана команда запуска сервера MCP.",
                ))
                .child(small(
                    "Только чтение снимка. Без изменения проекта и управления станком.",
                )),
        )
        .child(
            button(
                "leave-mcp",
                "Вернуться к проекту",
                false,
                cx,
                |d, w, c| d.select_page(Page::Home, w, c),
            )
            .aria_keyshortcuts("Escape")
            .child("К проекту"),
        )
}

#[cfg(test)]
mod tests {
    use super::{Page, Tab, tasks};

    #[test]
    fn task_sets_keep_post_out_of_recordings_and_datums_in_milling() {
        for tab in Tab::ALL {
            let pages: Vec<_> = tasks(tab).iter().map(|&(page, _)| page).collect();
            assert_eq!(pages.first(), Some(&Page::default()));
            assert_eq!(pages.last(), Some(&Page::Mcp));
            assert_eq!(pages.contains(&Page::Post), tab != Tab::View);
            assert_eq!(pages.contains(&Page::Construct), tab == Tab::Mill);
            assert_eq!(pages.contains(&Page::Stock), tab == Tab::Mill);
            for (index, page) in pages.iter().enumerate() {
                assert!(!pages[..index].contains(page), "{tab:?}: {page:?}");
            }
        }
    }

    #[test]
    fn delegated_task_tabs_only_offer_pages_handled_by_their_pane() {
        let pages = |tab| tasks(tab).iter().map(|&(page, _)| page).collect::<Vec<_>>();
        assert_eq!(pages(Tab::View), [Page::Home, Page::Mcp]);
        assert_eq!(
            pages(Tab::Laser),
            [Page::Home, Page::Cut, Page::Post, Page::Mcp]
        );
    }
}
