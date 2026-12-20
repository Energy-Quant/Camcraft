//! Explicit snapshot preview and export from the CamCraft GPUI ribbon brief and Photon file API.
use super::{Desktop, kit, ribbon::Page, sessions::Tab, strategies, workspace::button};
use crate::{
    mcp::{Process, Report, launch_command},
    mill::Job,
    post::Axes,
    tooling,
    types::Mode,
};
use gpui::{prelude::*, *};
use std::path::PathBuf;

pub(super) const SAVED: &str = "Снимок MCP сохранён · ";
pub(super) const FAILED: &str = "Снимок MCP не записан · ";

impl Desktop {
    pub(super) fn agent_panel(&self, cx: &mut Context<Self>) -> Div {
        if self.page != Page::Mcp {
            return div();
        }
        let preview = self.agent_report(cx);
        let can_export = preview.is_ok() && !self.dialog && self.pending.is_none();
        let body = match preview {
            Ok(report) => describe(self.active_tab().info().1, report),
            Err(reason) => kit::small(reason).text_color(rgb(kit::WARN)),
        };
        let mut actions = kit::col().flex_shrink_0().p(px(10.)).gap(px(6.));
        if let Some(command) = self.notice.as_deref().and_then(|s| s.strip_prefix(SAVED)) {
            actions = actions
                .child(kit::small("Последний снимок · запуск MCP"))
                .child(command_line(command));
        } else {
            actions = actions
                .child(kit::small("Пример запуска сервера · stdio"))
                .child(command_line("camcraft-gpui --mcp-context 'снимок.json'"));
        }
        if let Some(reason) = self.notice.as_deref().and_then(|s| s.strip_prefix(FAILED)) {
            actions = actions.child(kit::small(reason.to_owned()).text_color(rgb(kit::BAD)));
        }
        if can_export {
            actions = actions.child(
                button(
                    "mcp-export",
                    "Сохранить новый снимок MCP без перезаписи",
                    true,
                    cx,
                    Self::export_snapshot,
                )
                .h(px(30.))
                .bg(rgb(kit::PRIMARY))
                .text_color(rgb(kit::TEXT))
                .child("Сохранить снимок…"),
            );
        } else if self.dialog || self.pending.is_some() {
            actions = actions.child(kit::small("Дождитесь завершения действия."));
        }
        kit::panel(if self.compact { 256. } else { 300. })
            .mr(px(8.))
            .my(px(8.))
            .child(kit::cap("Контекст MCP", kit::Icon::Agent))
            .child(
                kit::col()
                    .flex_shrink_0()
                    .p(px(10.))
                    .gap(px(4.))
                    .child(kit::strong("Локально · только чтение").text_color(rgb(kit::SOFT)))
                    .child(kit::small("get_context читает сохранённую копию. Нет связи с окном, моделью ИИ или станком."))
                    .child(kit::strong("Что увидит агент")),
            )
            .child(kit::rule())
            .child(
                div()
                    .id("mcp-preview")
                    .role(Role::Group)
                    .aria_label("Данные для нового снимка MCP")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(10.))
                    .child(body),
            )
            .child(kit::rule())
            .child(actions)
    }

    fn agent_report(&self, cx: &mut Context<Self>) -> Result<Report, String> {
        let tab = self.active_tab();
        if matches!(tab, Tab::Mill | Tab::View) && (self.loading || self.error.is_some()) {
            return Err("Снимок недоступен: проверьте загрузку документа.".into());
        }
        let process = match tab {
            Tab::Mill => Process::Mill,
            Tab::Turn => Process::Turn,
            Tab::Laser => Process::Laser,
            Tab::View => Process::View,
        };
        let mut report = Report::new(process, self.current_name(cx), self.current_dirty(cx));
        match tab {
            Tab::Mill => {
                if self.draft.editing() {
                    return Err("Завершите ввод числа перед сохранением снимка.".into());
                }
                let job = self.draft.job.as_ref().ok_or("Нет фрезерного задания.")?;
                milling(&mut report, job)?;
            }
            Tab::Turn => {
                let job = self.turn.as_ref().ok_or("Нет токарного задания.")?;
                report.selection = format!("Вал XZ · {}", job.setup.cycle.scope());
                report.parameter("Точение", job.summary());
                report.post = job.setup.profile.label().into();
                report
                    .warnings
                    .push("Черновик. Нет проверки столкновений и станочного вывода.".into());
            }
            Tab::Laser => {
                let pane = self.photon.as_ref().ok_or("Нет проекта Photon.")?.read(cx);
                if pane.is_busy() {
                    return Err("Дождитесь завершения работы с проектом Photon.".into());
                }
                let context = pane.context();
                let (profile, details) = context.split_once('\n').unwrap_or(("Photon", &context));
                report.post = profile.into();
                report.selection = details.into();
                report
                    .warnings
                    .push("Проверка плана не подтверждает пригодность для станка.".into());
            }
            Tab::View => self.recording_report(&mut report)?,
        }
        report.validate()?;
        Ok(report)
    }

    fn recording_report(&self, report: &mut Report) -> Result<(), String> {
        let summary = self.summary.as_ref().ok_or("Откройте запись обработки.")?;
        let shown = self.shown.ok_or("Дождитесь отображения записи.")?;
        report.post = "Просмотр · постпроцессор не применяется".into();
        report
            .warnings
            .push("Это просмотр, не расчёт проходов по текущей наладке.".into());
        if let Some(pitch) = summary.pitch {
            report.parameter("Шаг сетки", format!("{pitch} мм"));
        }
        // A seek or playback can already have requested another frame.
        if shown.mode != Mode::Preview {
            report.selection = "Номинальная форма · кадр обработки не показан".into();
            return Ok(());
        }
        let frame = self.stats.ok_or("Нет данных показанного кадра.")?;
        let label = summary.labels.get(shown.frame).ok_or("Нет метки кадра.")?;
        report.selection = format!(
            "Кадр {} из 0…{} · {} · {}",
            shown.frame,
            summary.frames.saturating_sub(1),
            label.stage,
            label.motion
        );
        if label.blade >= 0 {
            report.parameter("Лопатка", label.blade.saturating_add(1).to_string());
        }
        let [x, y, z, a, c] = frame.pose;
        report.parameter(
            "Положение",
            format!("X {x} мм · Y {y} мм · Z {z} мм · A {a}° · C {c}°"),
        );
        report.parameter("Снято", format!("{} см³", frame.removed));
        report.parameter("Сверх модели", format!("{} см³", frame.extra));
        report.parameter("Зарез", format!("{} см³", frame.gouge));
        if frame.gouge > 0. {
            report.warnings.push("В записи обнаружен зарез.".into());
        }
        Ok(())
    }

    fn export_snapshot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Mcp || self.dialog || self.pending.is_some() {
            return;
        }
        let bytes = match self.agent_report(cx).and_then(Report::into_bytes) {
            Ok(bytes) => bytes,
            Err(reason) => {
                self.notice = Some(format!("{FAILED}{reason}"));
                cx.notify();
                return;
            }
        };
        self.dialog = true;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let file = rfd::AsyncFileDialog::new()
                .set_title("Новый снимок MCP без перезаписи")
                .add_filter("Снимок CamCraft", &["json"])
                .set_file_name("снимок.json")
                .save_file()
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                if let Some(file) = file {
                    this.write_snapshot(file.path().to_owned(), bytes, window, cx);
                } else {
                    this.dialog = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn write_snapshot(
        &mut self,
        path: PathBuf,
        bytes: Vec<u8>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let task = cx.background_spawn(async move { save(path, &bytes) });
        cx.spawn_in(w, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, _, cx| {
                this.dialog = false;
                this.notice = Some(match result {
                    Ok(command) => format!("{SAVED}{command}"),
                    Err(reason) => format!("{FAILED}{reason}"),
                });
                cx.notify();
            });
        })
        .detach();
    }
}

fn milling(report: &mut Report, job: &Job) -> Result<(), String> {
    let setup = job.setup;
    let cut = setup.cut;
    report.selection = strategies::face_summary(job)?;
    report.post = setup.profile.summary();
    report.parameter("Оси", setup.axes.label());
    let planar = setup.axes == Axes::Three;
    let caveat = if planar {
        report.parameter("Стратегия", setup.strategy.label());
        match super::stock::description(job) {
            Ok(blank) => report.parameter("Брусок и ноль", blank),
            Err(reason) => report.warnings.push(format!("Заготовка: {reason}")),
        }
        report.parameter("Зазор над заготовкой", format!("{} мм", setup.clearance_mm));
        strategies::PLUNGE_NOTE
    } else {
        "Расчёт проходов доступен только в режиме «3 оси»."
    };
    report.parameter("Оснастка", setup.accessories.summary());
    if setup.accessories.plate {
        report.parameter("Проверка оснастки", super::accessories::fixture_scope(job));
    }
    let (tool, holder) = tooling::tools()
        .get(cut.tool)
        .zip(tooling::holders().get(cut.holder))
        .ok_or("Инструмент или держатель не найден.")?;
    if planar && !tool.flat {
        report
            .warnings
            .push("Для проходов нужна плоская концевая фреза.".into());
    }
    report.parameter(
        "Сборка",
        format!(
            "{} · Ø{} мм · {} · вылет {} мм",
            tool.name, tool.diameter, holder.name, cut.stickout
        ),
    );
    let material = tooling::materials()
        .get(cut.material)
        .ok_or("Материал не найден.")?;
    let coolant = tooling::coolants()
        .get(cut.coolant)
        .ok_or("СОЖ не выбрана.")?;
    report.parameter("Материал и СОЖ", format!("{material} · {coolant}"));
    let rounded = |value: f64| {
        let short = (value * 10_000.).round() / 10_000.;
        ((value - short).abs() <= 1e-12).then_some(short)
    };
    let fz = rounded(cut.fz).map_or_else(|| cut.fz.to_string(), |v| format!("{v:.4}"));
    let ap = rounded(cut.ap).unwrap_or(cut.ap);
    let ae = rounded(cut.ae).unwrap_or(cut.ae);
    report.parameter(
        "Резание",
        format!(
            "Vc {} м/мин · fz {fz} мм/зуб · z {} · ap {ap} мм · ae {ae} мм",
            cut.vc, cut.teeth
        ),
    );
    match &job.rates {
        Ok(rates) => {
            report.parameter(
                "Оценка",
                format!(
                    "{:.1} об/мин · рез {:.1} мм/мин · врезание {:.1} мм/мин",
                    rates.rpm, rates.feed, rates.plunge
                ),
            );
            report.warnings.extend(rates.warnings.iter().cloned());
        }
        Err(reason) => report.warnings.push(reason.clone()),
    }
    if planar && setup.build {
        let m = job
            .motion
            .ok_or("Нет данных о движениях построенной траектории.")?;
        let [cut, links, plunge] = strategies::motion_lines(job, m);
        report.parameter("Рабочие отрезки", cut);
        report.parameter(
            "Траектория",
            format!(
                "Ходов: {} · Z переходов {:.3} мм · {links} · {plunge} · время цикла не рассчитано",
                m.moves, m.safe_z
            ),
        );
    }
    report.parameter("Состояние", job.message.clone());
    report
        .warnings
        .push(format!("{caveat} Нет проверки станка и выдачи УП."));
    Ok(())
}

fn describe(process: &str, report: Report) -> Div {
    let dirty = if report.dirty { " *" } else { "" };
    let mut body = kit::col()
        .flex_shrink_0()
        .gap(px(6.))
        .child(kit::small(format!("{process}{dirty}")))
        .child(kit::strong(report.document))
        .child(named("Выбор", report.selection))
        .child(named("Постпроцессор", report.post));
    for item in report.parameters {
        body = body.child(named(&item.name, item.value));
    }
    for warning in report.warnings {
        body = body.child(
            kit::small(warning)
                .text_color(rgb(kit::WARN))
                .flex_shrink_0(),
        );
    }
    body
}

fn named(name: &str, value: String) -> Div {
    kit::col()
        .flex_shrink_0()
        .child(kit::small(name.to_owned()))
        .child(div().min_w_0().whitespace_normal().child(value))
}

fn command_line(command: &str) -> Stateful<Div> {
    let text = kit::small(command.to_owned()).text_color(rgb(kit::TEXT));
    kit::row()
        .id("mcp-command")
        .role(Role::Status)
        .aria_label(command.to_owned())
        .bg(rgb(kit::INPUT))
        .min_w_0()
        .p(px(6.))
        .overflow_x_scroll()
        .child(text.flex_1().min_w_0().whitespace_normal())
}

fn save(mut path: PathBuf, bytes: &[u8]) -> Result<String, String> {
    if path.extension().is_none() {
        path.set_extension("json");
    }
    let command = launch_command(&path)?;
    photon_cam::io::atomic_write_noclobber(&path, bytes).map_err(|e| match e {
        photon_cam::Error::AlreadyExists(_) => "Файл уже существует. Укажите новое имя.",
        _ => "Не удалось записать файл. Проверьте права и свободное место.",
    })?;
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::{Axes, Job, Process, Report, milling};
    use crate::{mill::Command, surfaces};
    use std::sync::Arc;

    #[test]
    fn snapshot_never_attributes_planar_segments_to_five_axes() {
        let part = surfaces::recognize(&surfaces::demo().meshes).unwrap();
        let mut job = Job::new(Arc::new(part));
        let capture = |job: &Job| {
            let mut report = Report::new(Process::Mill, "Демо".into(), true);
            milling(&mut report, job).unwrap();
            String::from_utf8(report.into_bytes().unwrap()).unwrap()
        };
        job.apply(Command::Build).unwrap();
        let built = capture(&job);
        job.apply(Command::Axes(Axes::Five)).unwrap();
        let five = capture(&job);
        assert!(built.contains("Рабочие отрезки") && built.contains("6360"));
        assert!(!five.contains("Рабочие отрезки") && five.contains("5 осей"));
        assert!(five.contains("только в режиме"));
        assert!(built.contains("Z переходов") && built.contains("Врезание Z"));
        assert!(!five.contains("Траектория"));
    }
}
