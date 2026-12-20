//! Photon plan metrics, controller diagnostics and local read-only context from the desktop brief.
use super::{edit::exact, panels::object_name, *};
use crate::ui::shell::Step;

fn task(job: &Job, page: Page) -> Option<Step<Cmd>> {
    if page == Page::Mcp {
        return None;
    }
    if job.doc().objects.is_empty() {
        return Some(Step::new(
            "1 · Стол пуст",
            "Прямоугольник и круг — в ленте «Операции». Для SVG или PNG — «Импорт…» там же.",
            "Добавить прямоугольник",
            Cmd::Apply(Change::Add(Primitive::Rectangle)),
        ));
    }
    Some(match page {
        Page::Home => Step::new(
            "1 · Операции",
            if job.operation().is_some_and(|op| op.mode == Mode::Raster) {
                "PNG обрабатывается как растр. Проверьте скорость, мощность и шаг строк."
            } else {
                "Выберите операцию и режим контура. Затем проверьте скорость и мощность."
            },
            "Параметры",
            Cmd::Page(Page::Cut),
        ),
        Page::Cut => Step::new(
            "2 · Параметры",
            "Нажмите на число для ввода. Проверьте скорость, мощность и число проходов.",
            "Постпроцессор",
            Cmd::Page(Page::Post),
        ),
        Page::Post if job.blocked => Step::new(
            "3 · Проверка",
            "Разберите замечания для выбранного профиля. Сверьте поле и параметры операции. Материал не проверяется.",
            "Параметры",
            Cmd::Page(Page::Cut),
        ),
        Page::Post => Step::new(
            "3 · Проверка",
            "Сверьте профиль, поле и замечания. Материал не проверяется. Ctrl+S — копия .photon, без отправки на лазер.",
            "Сохранить копию…",
            Cmd::Save,
        ),
        _ => return None,
    })
}

pub(super) fn profile(target: Target) -> &'static str {
    match target {
        Target::Grbl => "GRBL 1.1",
        Target::Ruida => "Ruida RDC6442S",
    }
}

pub(super) fn verdict(job: &Job) -> (&'static str, u32) {
    if job.doc().objects.is_empty() {
        ("План пуст", WARN)
    } else if job.blocked {
        ("Проверка не пройдена", BAD)
    } else if job.issues.is_empty() {
        ("План без замечаний", OK)
    } else {
        ("Есть замечания", WARN)
    }
}

fn metric(value: f64) -> String {
    if value == 0. || (0.005..1e7).contains(&value) {
        format!("{value:.2}")
    } else {
        format!("{value:.2e}")
    }
}

// Some planning errors quote the name of an imported object. Keep the
// diagnostic but not the arbitrary user text between the outermost quotes.
fn refusal(issue: &str) -> String {
    let message = match (issue.split_once('«'), issue.rsplit_once('»')) {
        (Some((prefix, _)), Some((_, suffix))) => format!("{prefix}…{suffix}"),
        _ => issue.to_owned(),
    };
    let mut short: String = message.chars().take(240).collect();
    if message.chars().nth(240).is_some() {
        short.push('…');
    }
    short
}

// Never include file paths from a dialog, a failure to save, or a native title.
fn describe(job: &Job) -> String {
    let doc = job.doc();
    let [w, h] = doc.bed_mm.map(exact);
    let settings = match job.target {
        Target::Grbl => format!("$30 = {}", doc.s_max),
        Target::Ruida => format!(
            "{} / 32 слоёв, вектор",
            doc.operations.iter().filter(|op| op.enabled).count()
        ),
    };
    let mut text = format!(
        "Photon · {} · {settings}\nСтол {w} × {h} мм · операций: {}",
        profile(job.target),
        doc.operations.len()
    );
    if let Some(op) = job.operation() {
        let state = if op.enabled { "вкл" } else { "выкл" };
        text.push_str(&format!(
            "\nОперация {:02} · ID {} · объект ID {} · {} ({state})\n{} мм/с · {} % · проходов: {}",
            doc.operations
                .iter()
                .position(|entry| entry.id == op.id)
                .map_or(0, |i| i + 1),
            op.id,
            op.object_id,
            op.mode.ru(),
            exact(op.speed_mm_s),
            exact(op.power_pct),
            op.passes
        ));
        if matches!(op.mode, Mode::Fill | Mode::Raster) {
            text.push_str(&format!(" · шаг {} мм", exact(op.spacing_mm)));
        }
        if op.mode == Mode::Fill {
            text.push_str(&format!(" · угол {}°", exact(op.angle_deg)));
        }
        if let Some(obj) = doc.object(op.object_id) {
            let [x, y] = obj.origin.map(exact);
            let [width, height] = obj.size.map(exact);
            text.push_str(&format!("\nГабариты: X {x}, Y {y} · {width} × {height} мм"));
        }
    } else {
        text.push_str("\nНет выбранной операции");
    }
    text.push_str(&format!(
        "\nШтрихов: {} · {} мм · на подаче {} с",
        job.strokes.len(),
        metric(job.length_mm),
        metric(job.seconds)
    ));
    text.push_str(&format!("\nЗамечаний: {}", job.issues.len()));
    if let Some(issue) = job.issues.first() {
        text.push_str(if job.blocked {
            " · Отказ проверки: "
        } else {
            " · "
        });
        text.push_str(&refusal(issue));
    }
    text.push_str("\nБез вывода на станок");
    text
}

impl LaserPane {
    pub(super) fn task_tip(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.can_edit() {
            return None;
        }
        let step = task(self.job.as_ref()?, self.page)?;
        let show = matches!(step.action, Cmd::Page(_))
            || (self.page != Page::Home && matches!(step.action, Cmd::Apply(_)));
        Some(step.strip(show.then(|| control("photon-next", step.label, step.action, true, cx))))
    }

    pub(in crate::ui) fn context(&self) -> String {
        if let Some(busy) = self.busy {
            return format!("Photon · {busy} · контекст пока недоступен");
        }
        let Some(job) = &self.job else {
            return "Photon · нет проекта".into();
        };
        let mut text = describe(job);
        if self.edit.is_some() {
            text.push_str(" · незавершённый ввод не применён");
        }
        text
    }

    // A native report can contain thousands of issues. Keep the first error
    // visible above the sheet and page through the rest without clipping text.
    pub(super) fn diagnostics(&self, job: &Job, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        if job.doc().objects.is_empty() && self.page == Page::Home {
            return None; // The sheet has no operations yet; the first-step button explains why.
        }
        let bar = row()
            .id("photon-diagnostics")
            .px_3()
            .py_1()
            .gap(px(8.))
            .flex_shrink_0()
            .min_w_0()
            .bg(rgb(HEAD));
        let count = job.issues.len();
        let index = self.issue.min(count.saturating_sub(1));
        let inactive = job.operation().is_some_and(|op| !op.enabled);
        let reason = if let Some(issue) = job.issues.get(index) {
            issue.as_str()
        } else if inactive {
            "Операция отключена. Контур или рамка растра не входят в план. Пробел — включить."
        } else {
            return None;
        };
        let (label, ink) = if count == 0 {
            ("Выбор", MUTED)
        } else {
            (profile(job.target), verdict(job).1)
        };
        Some(
            bar.child(strong(label).text_color(rgb(ink)).flex_shrink_0())
                .child(
                    div()
                        .id("photon-diagnostic-text")
                        .text_size(px(12.))
                        .max_h(px(72.))
                        .overflow_y_scroll()
                        .min_w_0()
                        .flex_1()
                        .text_color(rgb(ink))
                        .child(reason.to_owned()),
                )
                .when(count > 1, |bar| {
                    bar.child(
                        control(
                            "photon-prev-issue",
                            "Предыдущее замечание",
                            Cmd::Issue(index.saturating_sub(1)),
                            self.can_edit() && index > 0,
                            cx,
                        )
                        .child("←"),
                    )
                    .child(small(format!("{} / {count}", index + 1)))
                    .child(
                        control(
                            "photon-next-issue",
                            "Следующее замечание",
                            Cmd::Issue(index + 1),
                            self.can_edit() && index + 1 < count,
                            cx,
                        )
                        .child("→"),
                    )
                }),
        )
    }

    pub(super) fn footer(&self, job: &Job, compact: bool) -> Div {
        let (state, ink) = verdict(job);
        let mut bar = kit::status()
            .h_auto()
            .min_h(px(40.))
            .py(px(4.))
            .flex_wrap()
            .child(small(if compact {
                "Офлайн"
            } else {
                "Без вывода на станок"
            }))
            .when(self.page != Page::Post, |bar| {
                bar.child(strong(profile(job.target)))
            })
            .child(small(state).text_color(rgb(ink)));
        let selection = self.selected().map(|op| {
            let state = if op.enabled { op.mode.ru() } else { "Выкл" };
            format!(
                "{} · {state} · {} мм/с · {} %",
                object_name(job, op),
                Field::display(op.speed_mm_s),
                Field::display(op.power_pct)
            )
        });
        if self.page != Page::Mcp
            && let Some(selection) = selection
        {
            bar = bar.child(small(selection).flex_1().min_w_0().truncate());
        } else {
            bar = bar.child(div().flex_1());
        }
        if job.strokes.is_empty() {
            return bar.child(small("Рабочих штрихов нет"));
        }
        bar.child(small(format!("Штрихи: {}", job.strokes.len())))
            .child(strong(format!("{} мм", metric(job.length_mm))))
            .child(small(format!("На подаче {} с", metric(job.seconds))))
    }
}

#[cfg(test)]
mod tests {
    use super::{Change, Cmd, Job, Mode, Page, Primitive, Target, describe, refusal, task};

    #[test]
    fn first_shape_leads_to_parameters_then_profile_preflight() {
        let mut job = Job::blank("Лист".into()).unwrap();
        assert!(task(&job, Page::Mcp).is_none());
        assert!(matches!(
            task(&job, Page::Home).unwrap().action,
            Cmd::Apply(Change::Add(Primitive::Rectangle))
        ));
        job.apply(Change::Add(Primitive::Rectangle)).unwrap();
        assert!(matches!(
            task(&job, Page::Home).unwrap().action,
            Cmd::Page(Page::Cut)
        ));
        assert!(matches!(
            task(&job, Page::Cut).unwrap().action,
            Cmd::Page(Page::Post)
        ));
        assert!(matches!(task(&job, Page::Post).unwrap().action, Cmd::Save));
        job.apply(Change::SMax(1)).unwrap();
        assert!(matches!(
            task(&job, Page::Post).unwrap().action,
            Cmd::Page(Page::Cut)
        ));
    }

    #[test]
    fn scale_refusal_is_from_grbl_only_and_follows_undo() {
        let mut job = Job::blank("Корпус".into()).unwrap();
        job.apply(Change::Add(Primitive::Rectangle)).unwrap();
        job.apply(Change::Bed([320., 210.])).unwrap();
        job.apply(Change::SMax(1)).unwrap();
        let grbl = describe(&job);
        assert!(job.blocked && grbl.contains("GRBL") && grbl.contains("S0"));
        assert!(grbl.contains("Отказ проверки") && grbl.contains("320 × 210 мм"));
        assert!(grbl.contains("20 мм/с") && grbl.contains("10 %"));
        assert!(!job.strokes.is_empty());

        job.apply(Change::Target(Target::Ruida)).unwrap();
        let rd = describe(&job);
        assert!(!job.blocked && rd.contains("RDC6442S"));
        assert!(!rd.contains("$30") && !rd.contains("Отказ проверки"));
        assert!(job.apply(Change::SMax(2000)).is_err());
        assert_eq!(job.doc().s_max, 1);
        job.apply(Change::Undo).unwrap();
        assert_eq!(describe(&job), grbl);
        job.apply(Change::Undo).unwrap();
        assert_eq!(job.doc().s_max, 1000);
        assert!(!job.blocked);
        assert_eq!(job.doc().name, "Корпус");
    }

    #[test]
    fn mcp_excludes_titles_and_uncommitted_or_inapplicable_values() {
        let mut job = Job::blank("Секретное название".into()).unwrap();
        assert!(describe(&job).contains("Отказ проверки"));
        job.apply(Change::Add(Primitive::Rectangle)).unwrap();
        assert!(!describe(&job).contains("шаг"));
        job.apply(Change::Mode(Mode::Fill)).unwrap();
        job.apply(Change::Angle(30.)).unwrap();
        let text = describe(&job);
        assert!(!text.contains("Секретное название"));
        assert!(text.contains("шаг 0.3 мм") && text.contains("угол 30°"));
        assert!(!refusal("Контур «/tmp/метка» нулевой длины").contains("/tmp"));
    }
}
