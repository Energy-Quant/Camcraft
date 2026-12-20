//! Bottom-left millimetre projection and native GPUI pointer input for Photon.
use super::*;
use std::cell::Cell;

type Screen = Point<Pixels>;

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub bounds: Bounds<Pixels>,
    pub scale: f64,
    pub bed: [f64; 2],
    pub origin: Screen,
}

fn xy(p: Screen) -> [f64; 2] {
    [f64::from(f32::from(p.x)), f64::from(f32::from(p.y))]
}

impl Frame {
    pub fn screen(self, [x, y]: [f64; 2]) -> Screen {
        self.origin + point(px((x * self.scale) as f32), px((-y * self.scale) as f32))
    }

    fn pick(self, job: &Job, pos: Screen) -> Option<u64> {
        if !plot::area(self).contains(&pos) {
            return None;
        }
        let [x, y] = xy(pos - self.origin);
        let mut best = 7_f64.powi(2);
        let mut id = None;
        for stroke in &job.strokes {
            for pair in stroke.points.windows(2) {
                let [a, b] = pair else { continue };
                let dx = (b[0] - a[0]) * self.scale;
                let dy = (b[1] - a[1]) * self.scale;
                let u = x - a[0] * self.scale;
                let v = -y - a[1] * self.scale;
                let len = dx * dx + dy * dy;
                if len <= 0. {
                    continue;
                }
                let t = ((u * dx + v * dy) / len).clamp(0., 1.);
                let d = (u - t * dx).powi(2) + (v - t * dy).powi(2);
                if d < best || (d == best && Some(stroke.operation_id) == job.selected) {
                    best = d;
                    id = Some(stroke.operation_id);
                }
            }
        }
        id
    }
}

pub(super) struct View {
    zoom: f64,
    pan: [f64; 2],
    drag: Option<Screen>,
    frame: Cell<Option<Frame>>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.,
            pan: [0.; 2],
            drag: None,
            frame: Cell::new(None),
        }
    }
}

impl View {
    fn project(&self, bounds: Bounds<Pixels>, bed: [f64; 2]) -> Option<Frame> {
        let w = f64::from(f32::from(bounds.size.width)) - 100.;
        let h = f64::from(f32::from(bounds.size.height)) - 78.;
        if w <= 0. || h <= 0. || bed.iter().any(|v| !v.is_finite() || *v <= 0.) {
            return None;
        }
        let scale = (w / bed[0]).min(h / bed[1]) * self.zoom;
        if !scale.is_finite() || scale <= 0. {
            return None;
        }
        let origin = bounds.center()
            + point(
                px(((self.pan[0] - 0.5) * bed[0] * scale) as f32),
                px(((self.pan[1] + 0.5) * bed[1] * scale) as f32),
            );
        Some(Frame {
            bounds,
            bed,
            scale,
            origin,
        })
    }

    fn shift(&mut self, frame: Frame, delta: Screen, factor: f64) {
        for ((offset, distance), side) in self.pan.iter_mut().zip(xy(delta)).zip(frame.bed) {
            let value = *offset + factor * distance / (side * frame.scale);
            if value.is_finite() {
                *offset = value.clamp(-0.5, 0.5);
            }
        }
    }

    pub(super) fn zoom(&mut self, factor: f64, anchor: Option<Screen>) {
        if !factor.is_finite() {
            return;
        }
        let next = (self.zoom * factor).clamp(0.35, 18.);
        if let (Some(anchor), Some(frame)) = (anchor, self.frame.get()) {
            self.shift(frame, anchor - frame.bounds.center(), self.zoom / next - 1.);
        }
        self.zoom = next;
    }
}

impl LaserPane {
    pub(super) fn stage(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let [w, h] = job.doc().bed_mm;
        let entity = cx.entity();
        let drawing = canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let error = window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    let pane = entity.read(cx);
                    let job = pane.job.as_ref()?;
                    let frame = pane.view.project(bounds, job.doc().bed_mm);
                    pane.view.frame.set(frame);
                    let frame = frame?;
                    plot::grid(frame, window, cx);
                    let pane = entity.read(cx);
                    let job = pane.job.as_ref()?;
                    plot::paths(frame, job, pane.travels, window).err()
                });
                if let Some(message) = error {
                    plot::label(
                        bounds.center() - point(px(144.), px(10.)),
                        message,
                        BAD,
                        window,
                        cx,
                    );
                }
            },
        )
        .absolute()
        .size_full();

        let surface = div()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(rgb(FIELD))
            .child(drawing)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|pane, event: &MouseDownEvent, window, cx| {
                    pane.activate(window, cx);
                    if let (Some(frame), Some(job)) = (pane.view.frame.get(), &pane.job)
                        && let Some(id) = frame.pick(job, event.position)
                    {
                        pane.act(Cmd::Apply(Change::Select(id)), window, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|pane, event: &MouseDownEvent, window, cx| {
                    pane.activate(window, cx);
                    pane.view.drag = Some(event.position);
                }),
            )
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|pane, _, _, _| pane.view.drag = None),
            )
            .on_mouse_up_out(
                MouseButton::Right,
                cx.listener(|pane, _, _, _| pane.view.drag = None),
            )
            .on_mouse_move(cx.listener(|pane, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Right)
                    && let (Some(pos), Some(frame)) = (pane.view.drag, pane.view.frame.get())
                {
                    pane.view.shift(frame, event.position - pos, 1.);
                    pane.view.drag = Some(event.position);
                    cx.notify();
                }
            }))
            .on_scroll(cx.listener(|pane, event: &ScrollEvent, _, cx| {
                let delta = match event.delta {
                    ScrollDelta::Pixels(p) => f64::from(f32::from(p.y)) * 0.002,
                    ScrollDelta::Lines(p) => f64::from(p.y) * 0.14,
                };
                pane.view
                    .zoom(delta.clamp(-0.45, 0.45).exp(), Some(event.position));
                cx.stop_propagation();
                cx.notify();
            }));

        let available = self.can_edit();
        let zoom = |id: &'static str,
                    name: &'static str,
                    sign: &'static str,
                    factor,
                    cx: &mut Context<Self>| {
            control(id, name, Cmd::Zoom(factor), available, cx)
                .w(px(28.))
                .bg(rgb(HEAD))
                .text_size(px(17.))
                .child(sign)
        };
        let dock = kit::dock()
            .child(zoom("photon-zoom-out", "Отдалить", "−", 0.8, cx))
            .child(
                small(format!("{:.0} %", self.view.zoom * 100.))
                    .w(px(54.))
                    .text_center()
                    .text_color(rgb(TEXT)),
            )
            .child(zoom("photon-zoom-in", "Приблизить", "+", 1.25, cx))
            .child(
                control("photon-fit", "Вписать стол", Cmd::Fit, available, cx)
                    .aria_keyshortcuts("F")
                    .bg(rgb(HEAD))
                    .child("Вписать"),
            )
            .child(div().w(px(1.)).h(px(18.)).bg(rgb(LINE)))
            .child(
                small(format!("{w} × {h} мм"))
                    .px(px(8.))
                    .min_w_0()
                    .truncate(),
            );
        col()
            .flex_1()
            .overflow_hidden()
            .child(surface)
            .child(row().flex_shrink_0().justify_center().child(dock))
    }
}
