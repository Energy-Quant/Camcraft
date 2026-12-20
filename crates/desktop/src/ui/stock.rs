//! Transient inspection of the current milling recipe using GPUI's public task API.
mod bar;
mod comparison;
#[cfg(test)]
mod tests;

use super::{Desktop, kit, ribbon::Page, sessions::Tab};
use crate::{
    mill::{
        Job, Origin,
        removal::{Frame, Request},
    },
    post::Axes,
    types::{Mode, View},
};
use gpui::{AppContext, Context, Window};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Threshold {
    Fine,
    #[default]
    Normal,
    Wide,
}

impl Threshold {
    fn next(self) -> Self {
        match self {
            Self::Fine => Self::Normal,
            Self::Normal => Self::Wide,
            Self::Wide => Self::Fine,
        }
    }

    fn mm(self) -> f64 {
        match self {
            Self::Fine => 0.01,
            Self::Normal => 0.05,
            Self::Wide => 0.1,
        }
    }

    fn label(self) -> String {
        format!("±{:.2} мм", self.mm()).replace('.', ",")
    }
}

// A saved nominal view (step = None) differs from a first visit to the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct StockView {
    step: Option<usize>,
    compare: bool,
    threshold: Threshold,
}

impl StockView {
    fn at(self, step: Option<usize>) -> Self {
        Self {
            step,
            compare: step.is_some() && self.compare,
            ..self
        }
    }

    fn map(self, last: usize, cycle: bool) -> Self {
        Self {
            step: Some(self.step.unwrap_or(last)),
            compare: cycle || !self.compare,
            threshold: if cycle {
                self.threshold.next()
            } else {
                self.threshold
            },
        }
    }

    fn tolerance(self) -> Option<f64> {
        self.compare.then(|| self.threshold.mm())
    }
}

#[derive(Default)]
pub(super) struct Inspection {
    ticket: Option<Arc<()>>,
    cancel: Option<Arc<AtomicBool>>,
    view: StockView,
    pub(super) frame: Option<Frame>,
    error: Option<String>,
}

impl Inspection {
    pub(super) fn pending(&self) -> bool {
        self.ticket.is_some()
    }

    fn position(&self) -> Option<usize> {
        self.view.step
    }

    pub(super) fn cancel_running(&mut self) {
        if let Some(flag) = self.cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
    }

    fn request(&mut self, view: StockView) {
        self.cancel_running();
        *self = Self {
            ticket: view.step.map(|_| Arc::new(())),
            cancel: view.step.map(|_| Arc::new(AtomicBool::new(false))),
            view,
            ..Self::default()
        };
    }

    fn finish(&mut self, ticket: &Arc<()>, result: Result<Frame, String>) {
        if !self.ticket.as_ref().is_some_and(|t| Arc::ptr_eq(t, ticket)) {
            return;
        }
        self.ticket = None;
        match result {
            Ok(frame)
                if self.view.step == Some(frame.step)
                    && self.view.tolerance()
                        == frame.comparison.as_ref().map(|c| c.tolerance_mm) =>
            {
                self.frame = Some(frame);
            }
            Ok(_) => self.error = Some("Кадр не соответствует выбранному ходу или порогу.".into()),
            Err(error) => self.error = Some(error),
        }
    }

    pub(super) fn status(&self, job: &Job) -> (String, u32) {
        if job.setup.axes != Axes::Three {
            return (
                "Съём доступен только для плоских проходов +Z в режиме «3 оси».".into(),
                kit::WARN,
            );
        }
        if let Some(reason) = &self.error {
            return (format!("Показан номинал вместо съёма. {reason}"), kit::BAD);
        }
        if self.pending() {
            return (
                "Остаток обновится автоматически. Столкновения по сетке не проверяются.".into(),
                kit::SOFT,
            );
        }
        let Some(frame) = &self.frame else {
            return (
                "Номинальная деталь · без отображения съёма.".into(),
                kit::TEXT,
            );
        };
        let tip = frame.tip.map_or_else(
            || "Позиция не задана".into(),
            |[x, y, z]| format!("Локально: X {x:.3}  Y {y:.3}  Z {z:.3} мм"),
        );
        let status = if frame.step > 0 {
            format!(
                "{tip} · рез и врезание {:.2} с без быстрых · суммарно {:.3} см³ · оценка по сетке, без проверки столкновений.",
                frame.seconds,
                frame.removed_mm3 / 1000.
            )
        } else if job.plan().active > 0 {
            format!(
                "Вход после {:03} · суммарно снято {:.3} см³ · оценка по сетке, без проверки столкновений.",
                job.plan().active * 10,
                frame.removed_mm3 / 1000.
            )
        } else {
            "Исходная заготовка · обработка ещё не началась. Оценка по сетке, без проверки столкновений.".into()
        };
        (status, kit::TEXT)
    }
}

fn total(job: &Job) -> usize {
    job.motion.map_or(0, |motion| motion.moves)
}

fn origin_name(origin: Origin) -> &'static str {
    match origin {
        Origin::Center => "центр XY",
        Origin::Corner => "минимум XY",
    }
}

pub(super) fn description(job: &Job) -> Result<String, String> {
    let blank = job.blank()?;
    let [x, y, z] = blank.size();
    let p = blank.origin;
    Ok(format!(
        "{x:.3} × {y:.3} × {z:.3} мм · XY по {:.3} мм · локальный ноль: {}, верх, XYZ модели ({:.3}, {:.3}, {:.3}) мм · не WCS",
        job.setup.stock.side_mm,
        origin_name(job.setup.stock.origin),
        p.x,
        p.y,
        p.z,
    ))
}

impl super::mill::Draft {
    // Switching the 3D workspace can park twice, before and after swapping drafts.
    // A chrome reset on another page must not replace an already saved view.
    fn remember_stock(&mut self, page: Page) {
        if page == Page::Stock {
            self.parked_stock = Some(self.stock.view);
        }
    }
}

impl Desktop {
    pub(super) fn inspecting_stock(&self) -> bool {
        self.page == Page::Stock && self.active_tab() == Tab::Mill
    }

    fn invalidate_stock_view(&mut self) {
        self.click_start = None;
        self.scene.overlay_revision = self.scene.overlay_revision.saturating_add(1);
    }

    pub(super) fn discard_stock(&mut self) {
        if self.draft.stock.position().is_some() {
            self.invalidate_stock_view();
            self.fit();
        }
        self.draft.stock.cancel_running();
        self.draft.stock = Inspection::default();
    }

    pub(super) fn park_stock(&mut self) {
        self.draft.pending_op = None;
        self.draft.remember_stock(self.page);
        self.discard_stock();
    }

    pub(super) fn resume_stock(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(view) = self.draft.parked_stock.take() {
            self.show_stock_view(view, w, cx);
        } else {
            self.refresh_stock(w, cx);
        }
    }

    pub(super) fn retain_stock_options(&mut self) {
        let previous = self.draft.stock.view;
        self.discard_stock();
        self.draft.stock.view = StockView {
            step: None,
            ..previous
        };
    }

    pub(super) fn refresh_stock(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = &mut self.draft.job else {
            return;
        };
        if job.assembly_visible() {
            if let Err(reason) = job.show_assembly(false) {
                self.draft.error = Some(reason);
                return;
            }
            self.scene.view = View::Part;
            self.scene.mode = Mode::Model;
            self.invalidate_stock_view();
            self.fit();
        }
        self.draft.error = None;
        if let Some(job) = &self.draft.job
            && job.setup.axes == Axes::Three
        {
            self.show_stock(Some(total(job)), w, cx);
        }
    }

    fn show_stock(&mut self, step: Option<usize>, w: &mut Window, cx: &mut Context<Self>) {
        self.show_stock_view(self.draft.stock.view.at(step), w, cx);
    }

    pub(super) fn change_map(&mut self, cycle: bool, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(job) = &self.draft.job
            && job.setup.axes == Axes::Three
        {
            self.show_stock_view(self.draft.stock.view.map(total(job), cycle), w, cx);
        }
    }

    fn show_stock_view(&mut self, view: StockView, w: &mut Window, cx: &mut Context<Self>) {
        if !self.inspecting_stock() || !self.can_navigate(cx) || self.error.is_some() {
            return;
        }
        w.focus(&self.focus, cx);
        self.draft.error = None;
        if self.draft.stock.position().is_none() != view.step.is_none() {
            self.fit();
        }
        self.draft.stock.request(view);
        // Retire the old pixels before computation, including while another draw is in flight.
        self.invalidate_stock_view();
        if view.step.is_some() {
            self.compute_stock(w, cx);
        }
        self.submit();
        cx.notify();
    }

    // One background calculation per window. A newer step replaces the waiting
    // ticket, even if the previous part has been parked or replaced entirely.
    fn compute_stock(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.stock_busy || !self.inspecting_stock() {
            return;
        }
        let Some(ticket) = self.draft.stock.ticket.clone() else {
            return;
        };
        let Some(job) = self.draft.job.as_ref() else {
            return;
        };
        let view = self.draft.stock.view;
        let Some(step) = view.step else { return };
        let request = match Request::new(job, step) {
            Ok(request) => {
                let request = request.with_comparison(view.tolerance());
                match self.draft.stock.cancel.clone() {
                    Some(flag) => request.with_cancel(flag),
                    None => request,
                }
            }
            Err(reason) => {
                self.draft.stock.finish(&ticket, Err(reason));
                return;
            }
        };
        self.stock_busy = true;
        let task = cx.background_spawn(async move { request.compute() });
        cx.spawn_in(w, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.stock_busy = false;
                if this.inspecting_stock() {
                    if this.error.is_some() {
                        this.discard_stock();
                    } else {
                        this.draft.stock.finish(&ticket, result);
                        this.compute_stock(w, cx);
                    }
                    this.submit();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn stock_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(job) = &self.draft.job else {
            return false;
        };
        let axes = job.setup.axes;
        let last = total(job);
        let step = self.draft.stock.position().unwrap_or(0);
        let target = match key {
            "home" => 0,
            "end" => last,
            "left" | "up" => step.saturating_sub(1),
            "right" | "down" => step.saturating_add(1).min(last),
            _ => return false,
        };
        if axes == Axes::Three && self.draft.stock.position() != Some(target) {
            self.draft.pending_op = None;
            self.show_stock(Some(target), w, cx);
        }
        true
    }
}
