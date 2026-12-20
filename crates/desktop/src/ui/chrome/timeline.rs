//! Playback chrome and captured timeline scrubbing from local viewer design notes.
use super::*;
use std::{cell::Cell, rc::Rc};

// A paused drag follows its target; playback follows the picture. Before
// the first picture arrives, report the selected frame, not a fictitious 0.
fn track_position(
    shown: Option<usize>,
    target: usize,
    last: usize,
    playing: bool,
) -> (usize, bool) {
    let frame = shown.filter(|_| playing).unwrap_or(target).min(last);
    (frame, shown != Some(frame))
}

impl Desktop {
    pub(in crate::ui) fn chrome_footer(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let layout = self.viewer_layout(window);
        let history = self.summary.as_ref().is_some_and(|s| s.frames > 0);
        let playback = history && self.scene.mode == Mode::Preview && self.error.is_none();
        let mut footer = kit::col().flex_shrink_0().bg(rgb(kit::FIELD));
        let safety = kit::col()
            .flex_1()
            .child(kit::small(if history {
                "Синтетический просмотр · не УП"
            } else {
                "Только просмотр · не УП"
            }))
            .child(kit::small("Без проверки столкновений").text_color(rgb(WARN)));
        let navigation = row()
            .id("viewer-navigation")
            .overflow_x_scroll()
            .justify_center()
            .gap(px(8.))
            .px(px(16.))
            .py(px(8.))
            .flex_shrink_0()
            .when(layout.scroll_dock, |d| d.justify_start());
        if !playback {
            if self.summary.is_some() && self.error.is_none() {
                footer = footer.child(navigation.child(self.camera_dock(cx)));
            } else {
                footer = footer.child(div().h(px(8.)));
            }
            let state = if self.error.is_some() {
                "Ошибка просмотра"
            } else if self.loading || (self.summary.is_some() && self.shown.is_none()) {
                "Загрузка…"
            } else if self.shown.is_some_and(|s| s.mode == Mode::Preview) {
                "Загрузка модели…"
            } else if self.summary.is_some() {
                "Номинальная форма"
            } else {
                "Откройте модель или запись"
            };
            return footer
                .child(
                    kit::status()
                        .child(kit::icon(Icon::Cube))
                        .child(kit::strong(state))
                        .child(safety.items_end()),
                )
                .into_any_element();
        }
        let dock = self.camera_dock(cx);
        let status = self.frame_status();
        if layout.split_dock {
            footer = footer
                .child(row().px(px(16.)).pt(px(6.)).child(safety).child(status))
                .child(navigation.child(dock));
        } else {
            footer = footer.child(navigation.child(safety).child(dock).child(status));
        }
        footer
            .child(self.playback_bar(layout, window, cx))
            .into_any_element()
    }

    fn frame_status(&self) -> Div {
        let mut status = kit::col().flex_1().items_end();
        let Some(summary) = self.summary.as_ref() else {
            return status;
        };
        let Some(index) = displayed_frame(self.shown, summary.frames) else {
            return status.child(kit::small("Загрузка кадра…"));
        };
        let stage = if index == summary.frames.saturating_sub(1) {
            "Конец обработки"
        } else {
            summary
                .labels
                .get(index)
                .map_or("Предпросмотр", |l| panels::stage_name(&l.stage))
        };
        status = status.child(kit::strong(stage.to_owned()).max_w_full().truncate());
        if let Some(frame) = self.stats {
            if frame.gouge > 0. {
                status = status.child(
                    kit::small(format!("Зарез {}", panels::volume(frame.gouge, 3)))
                        .text_color(rgb(kit::BAD)),
                );
            } else if frame.extra > 0. {
                status = status.child(
                    kit::small(format!("Сверх модели {}", panels::volume(frame.extra, 1)))
                        .text_color(rgb(WARN)),
                );
            } else {
                status = status.child(kit::small(format!(
                    "Снято {}",
                    panels::volume(frame.removed, 1)
                )));
            }
        }
        status
    }

    fn playback_bar(
        &self,
        layout: ViewerLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ready = self.shown.is_some() && !self.loading && self.error.is_none();
        let frames = self.summary.as_ref().map_or(0, |s| s.frames);
        let last = frames.saturating_sub(1);
        let shown = displayed_frame(self.shown, frames);
        let (frame, pending) =
            track_position(shown, self.transport.frame, last, self.transport.playing);
        let controls = row()
            .flex_shrink_0()
            .gap(px(2.))
            .child(self.control("start", "|◀", None, Action::Seek(0), false, ready, cx))
            .child(self.control("previous", "−1", None, Action::Step(-1), false, ready, cx))
            .child(self.control(
                "play",
                if self.transport.playing {
                    "Пауза"
                } else {
                    "▶ Пуск"
                },
                None,
                Action::Play,
                self.transport.playing,
                ready,
                cx,
            ))
            .child(self.control("next", "+1", None, Action::Step(1), false, ready, cx))
            .child(self.control(
                "end",
                "▶|",
                None,
                Action::Seek(usize::MAX),
                false,
                ready,
                cx,
            ));
        let mut speeds = row().flex_shrink_0().gap(px(2.));
        for (id, label, speed) in [
            ("speed-half", "0,5×", 0.5),
            ("speed-one", "1×", 1.),
            ("speed-two", "2×", 2.),
            ("speed-four", "4×", 4.),
        ] {
            speeds = speeds.child(self.control(
                id,
                label,
                None,
                Action::Speed(speed),
                self.transport.speed == speed,
                ready,
                cx,
            ));
        }
        let info = kit::small(format!(
            "{} {frame} / {last}",
            if pending { "К кадру" } else { "Кадр" }
        ))
        .min_w(px(132.))
        .flex_shrink_0()
        .text_color(rgb(if pending { SOFT } else { TEXT }));
        let track = self.seek_bar(last, frame, ready, window, cx);
        let bar = kit::status()
            .when(!layout.split_dock, |d| {
                d.child(kit::icon(Icon::Record))
                    .child(kit::strong("История"))
            })
            .child(controls);
        if layout.split_track {
            kit::col()
                .child(row().px(px(20.)).child(track).child(info))
                .child(bar.child(div().flex_1()).child(speeds))
        } else {
            bar.child(track).child(info).child(speeds)
        }
    }

    fn seek_bar(
        &self,
        last: usize,
        frame: usize,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let drag = window
            .use_keyed_state("history-seek-drag", cx, |_, _| Rc::new(Cell::new(false)))
            .read(cx)
            .clone();
        if !enabled {
            drag.set(false);
        }
        let seek = Rc::new(cx.listener(|this, frame: &usize, window, cx| {
            this.act(Action::Seek(*frame), window, cx);
        }));
        let amount = if last == 0 {
            0.
        } else {
            (frame as f64 / last as f64).clamp(0., 1.) as f32
        };
        let ticks = self
            .summary
            .iter()
            .flat_map(|s| s.stages.values())
            .filter(|&&start| start > 0 && start < last)
            .map(|&start| {
                div()
                    .absolute()
                    .left(relative(start as f32 / last.max(1) as f32))
                    .top(px(8.))
                    .h(px(10.))
                    .w(px(2.))
                    .bg(rgb(MUTED))
            });
        let events = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                if !enabled {
                    return;
                }
                let down_drag = drag.clone();
                let down_seek = seek.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                        return;
                    }
                    let inside = bounds.contains(&event.position);
                    down_drag.set(inside);
                    if inside {
                        down_seek(&frame_at(bounds, event.position.x, last), window, cx);
                        cx.stop_propagation();
                    }
                });
                let move_drag = drag.clone();
                let move_seek = seek.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture || !move_drag.get() {
                        return;
                    }
                    if !event.dragging() {
                        move_drag.set(false);
                        return;
                    }
                    move_seek(&frame_at(bounds, event.position.x, last), window, cx);
                    cx.stop_propagation();
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && event.button == MouseButton::Left
                        && drag.replace(false)
                    {
                        seek(&frame_at(bounds, event.position.x, last), window, cx);
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .inset_0();
        let mut track = div()
            .id("history-seek")
            .relative()
            .flex_1()
            .mx(px(8.))
            .min_w(px(100.))
            .h(px(26.))
            .rounded(px(3.))
            .role(Role::Slider)
            .aria_label("Кадр истории")
            .aria_orientation(Orientation::Horizontal)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(last as f64)
            .aria_numeric_value(frame as f64)
            .aria_numeric_value_step(1.)
            .aria_description(if enabled {
                ""
            } else {
                "Недоступно в текущем режиме"
            })
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(11.))
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(rgb(kit::LINE)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(11.))
                    .w(relative(amount))
                    .h(px(4.))
                    .bg(rgb(BLUE)),
            )
            .children(ticks)
            .child(
                div()
                    .absolute()
                    .left(relative(amount))
                    .top(px(7.))
                    .ml(px(-6.))
                    .size(px(12.))
                    .rounded(px(6.))
                    .bg(rgb(TEXT))
                    .border_2()
                    .border_color(rgb(BLUE)),
            )
            .child(events);
        if enabled {
            let increment =
                cx.listener(|this, _: &(), window, cx| this.act(Action::Step(1), window, cx));
            let decrement =
                cx.listener(|this, _: &(), window, cx| this.act(Action::Step(-1), window, cx));
            track = track
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    increment(&(), window, cx)
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    decrement(&(), window, cx)
                })
                .focusable()
                .tab_index(0)
                .cursor_pointer()
                .hover(|style| style.bg(rgb(HOVER)))
                .focus(|style| style.bg(rgb(SELECTED)))
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    let action = match event.keystroke.key.as_str() {
                        "left" | "down" => Action::Step(-1),
                        "right" | "up" => Action::Step(1),
                        "pageup" => Action::Step(100),
                        "pagedown" => Action::Step(-100),
                        "home" => Action::Seek(0),
                        "end" => Action::Seek(usize::MAX),
                        _ => return,
                    };
                    cx.stop_propagation();
                    this.act(action, window, cx);
                }));
        } else {
            track = track.opacity(0.4);
        }
        track.into_any_element()
    }
}

fn frame_at(bounds: Bounds<Pixels>, x: Pixels, last: usize) -> usize {
    let width = f32::from(bounds.size.width);
    if !width.is_finite() || width <= 0. {
        return 0;
    }
    let ratio = (f32::from(x - bounds.origin.x) / width).clamp(0., 1.);
    if !ratio.is_finite() {
        return 0;
    }
    ((ratio as f64 * last as f64).round() as usize).min(last)
}

#[cfg(test)]
mod tests {
    use super::track_position;

    #[test]
    fn pending_seek_does_not_replace_the_displayed_frame_during_playback() {
        assert_eq!(track_position(None, 8, 10, true), (8, true));
        assert_eq!(track_position(Some(6), 8, 10, true), (6, false));
        assert_eq!(track_position(Some(6), 8, 10, false), (8, true));
        assert_eq!(track_position(Some(8), 8, 10, false), (8, false));
        assert_eq!(track_position(Some(8), usize::MAX, 10, false), (10, true));
    }
}
