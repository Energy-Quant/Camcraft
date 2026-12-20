//! Contextual next steps from the CamCraft desktop brief and GPUI's public event API.
use super::{Desktop, ribbon::Page, sessions::Tab, shell::Step, workspace::button};
use crate::{
    mill::{Command, Job},
    post::{Axes, Pair, Profile},
    tooling,
    types::View,
};
use gpui::{App, Context, Div, div};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Next {
    Go(Page),
    Face(usize),
    Import,
    Build,
    ToggleMap,
    Save,
    Ironmac,
    Recording,
    Play,
    Help,
}

impl Next {
    fn needs_button(self) -> bool {
        matches!(self, Self::Go(_) | Self::Face(_) | Self::Ironmac)
    }
}

impl Desktop {
    fn next_step(&self, cx: &App) -> Option<Step<Next>> {
        // A pending draw isn't a modal: hiding the strip would resize the viewport again.
        if self.page == Page::Mcp
            || self.loading
            || self.file_busy(cx)
            || self.wizard.is_some()
            || self.pending.is_some()
        {
            return None;
        }
        if self.inspecting_stock()
            && self.error.is_none()
            && let Some(job) = self.draft.job.as_ref()
            && job.setup.axes == Axes::Three
            && (job.part.open_body.is_some() || !job.part.faces.iter().any(|f| f.eligible))
            && let Some(step) = prerequisite(job, Page::Stock)
        {
            return Some(step);
        }
        if self.inspecting_stock()
            && self.error.is_none()
            && let Some(job) = self.draft.job.as_ref()
            && job.setup.axes == Axes::Three
            && job.plan().blocker().is_some()
        {
            return Some(blocked_operation());
        }
        if self.inspecting_stock()
            && self.error.is_none()
            && self.draft.job.as_ref()?.setup.axes == Axes::Three
            && let Some(step) = self
                .draft
                .stock
                .advice(self.draft.job.as_ref().map_or(0, |job| job.plan().active))
        {
            return Some(step);
        }
        match self.active_tab() {
            Tab::Mill if self.error.is_none() => milling(
                self.draft.job.as_ref()?,
                self.page,
                self.scene.view,
                self.draft.editing(),
            ),
            Tab::Turn if self.turn.is_some() => turning(self.page),
            Tab::View => Some(recording(
                self.summary
                    .as_ref()
                    .filter(|_| self.error.is_none())
                    .map_or(0, |s| s.frames),
                self.transport.playing,
            )),
            _ => None,
        }
    }

    pub(super) fn guidance(&self, cx: &mut Context<Self>) -> Div {
        let Some(step) = self.next_step(cx) else {
            return div();
        };
        let duplicate = self.active_tab() == Tab::Mill
            && matches!(step.action, Next::Go(target) if self.ribbon_correction() == Some(target));
        if duplicate || !step.action.needs_button() {
            return step.strip(None);
        }
        step.strip(Some(button(
            "guide-next",
            step.label,
            false,
            cx,
            move |d, w, cx| {
                // A page change or modal may have overtaken the displayed button.
                if d.next_step(cx) != Some(step) {
                    return;
                }
                d.restore_workspace_focus(w, cx);
                match step.action {
                    Next::Go(page) => d.select_page(page, w, cx),
                    Next::Face(id) => d.mill_command(Command::Select(Some(id)), w, cx),
                    Next::Ironmac => d.change_profile(Profile::for_pair(Pair::HncReview), w, cx),
                    _ => return,
                }
            },
        )))
    }
}

fn prerequisite(job: &Job, page: Page) -> Option<Step<Next>> {
    if job.part.open_body.is_some() {
        return Some(Step::new(
            "Геометрия",
            "Есть незамкнутая оболочка или несогласованные швы. Исправьте сетку, затем Ctrl+O — открыть модель снова.",
            "Открыть модель…",
            Next::Import,
        ));
    }
    let faces = &job.part.faces;
    let selected = job.setup.face.and_then(|index| faces.get(index));
    if selected.is_none_or(|face| !face.eligible) {
        return Some(match faces.iter().position(|face| face.eligible) {
            Some(index) => Step::new(
                "Грань",
                "Щёлкните плоский верх или выберите первую подходящую грань. Построения сбросятся.",
                "Выбрать подходящую грань",
                Next::Face(index),
            ),
            None => Step::new(
                "Грань",
                "Не найдено подходящих граней. Ctrl+O — открыть модель с плоским верхом.",
                "Открыть модель…",
                Next::Import,
            ),
        });
    }
    let tool = tooling::tools().get(job.setup.cut.tool);
    if job.rates.is_err() || tool.is_none_or(|tool| !tool.flat) {
        let (label, action) = if page == Page::Tool {
            ("Подсказки · F1", Next::Help)
        } else {
            ("Инструмент", Next::Go(Page::Tool))
        };
        return Some(Step::new(
            "Фреза",
            "Для проходов выберите в каталоге плоскую концевую фрезу и проверьте патрон.",
            label,
            action,
        ));
    }
    None
}

fn blocked_operation() -> Step<Next> {
    Step::new(
        "Нет остатка",
        "Выберите первую непостроенную операцию и нажмите Enter. Затем пересчитайте следующие по порядку.",
        "Порядок расчёта",
        Next::Help,
    )
}

fn milling(job: &Job, page: Page, view: View, editing: bool) -> Option<Step<Next>> {
    use Page::*;
    let setup = job.setup;
    let review = setup.profile.pair == Pair::HncReview;
    if page == Mcp || (review && (page == Post || matches!(view, View::Machine | View::Table))) {
        return None;
    }
    if editing {
        return Some(Step::new(
            "Ввод числа",
            "Enter — принять значение, Esc — отменить ввод и вернуться к задаче.",
            "Подсказки · F1",
            Next::Help,
        ));
    }
    if job.plan().blocker().is_some() {
        return Some(blocked_operation());
    }
    if setup.axes == Axes::Three
        && matches!(page, Home | Tool | Cut | Paths)
        && let Some(step) = prerequisite(job, page)
    {
        return Some(step);
    }
    let strategies = |stage, hint| Step::new(stage, hint, "Стратегии", Next::Go(Paths));
    Some(match page {
        Home => match setup.axes {
            Axes::Three => Step::new(
                "1 · Грань",
                "Верхняя грань выбрана. Проверьте фрезу, патрон и вылет инструмента.",
                "Инструмент",
                Next::Go(Tool),
            ),
            Axes::Four => strategies(
                "4 оси",
                "Сравните нормали граней с осью Z детали. Подача с поворотом не рассчитывается.",
            ),
            Axes::Indexed => strategies(
                "3+2",
                "Изучите наклон граней. Это анализ без расчёта индексации и отвода.",
            ),
            Axes::Five if review => strategies(
                "5 осей",
                "Сравните наклон граней. Обзор IRONMAC с HNC-848-D не рассчитывает проходы.",
            ),
            Axes::Five => strategies(
                "5 осей",
                "В «Стратегиях» — анализ граней и «Показать IRONMAC». Без расчёта проходов.",
            ),
        },
        Tool => Step::new(
            "2 · Инструмент",
            "Проверьте патрон и вылет. Клавиша B — осмотр сборки и возврат к детали.",
            "Режимы",
            Next::Go(Cut),
        ),
        Cut => strategies(
            "3 · Режимы",
            "Сверьте материал, подачу, глубину и шаг. Для ввода нажмите на число.",
        ),
        Fixture => strategies(
            "Оснастка",
            "Сверьте габариты плиты и губок. Это не полная проверка столкновений.",
        ),
        Construct => strategies(
            "Построения",
            "Проверьте центр, ось и контур грани. Это ориентиры, не смещение WCS.",
        ),
        Paths | Post if setup.axes == Axes::Five && !review => Step::new(
            "5 осей · обзор",
            "HNC-848-D заменит профиль и сбросит настройки поста, включая WCS. Только обзор.",
            "Показать IRONMAC",
            Next::Ironmac,
        ),
        Paths if setup.axes != Axes::Three => Step::new(
            "Анализ",
            if review {
                "Откройте обзор IRONMAC с HNC-848-D. Расчёта ориентации в резе и RTCP нет."
            } else {
                "Листайте грани ↑ / ↓ и сравните наклон нормалей к Z детали. Это не углы станка."
            },
            "Постпроцессор",
            Next::Go(Post),
        ),
        Paths if setup.build => Step::new(
            "5 · Проверка",
            "Проверьте входы по Z, проходы и переходы. Посмотрите остаток на бруске.",
            "Съём",
            Next::Go(Stock),
        ),
        Paths => Step::new(
            "4 · Стратегии",
            "Задайте направление и зазор над заготовкой. Enter — построить проходы.",
            "Построить",
            Next::Build,
        ),
        Stock if setup.axes != Axes::Three => {
            strategies("Съём", "Только для трёх осей и плоского верха +Z.")
        }
        Stock if !setup.build => strategies(
            if job.plan().active > 0 {
                "Вход"
            } else {
                "Брусок"
            },
            "Проверьте припуск и локальный ноль. Enter — построить проходы. Смена заготовки уберёт проходы.",
        ),
        Stock => Step::new(
            "6 · Съём",
            "Бирюзовый — обработано · янтарный — исходный верх. Карта ΔZ сравнит с моделью. Ctrl+S — копия .ccjob, не УП.",
            "Сохранить копию…",
            Next::Save,
        ),
        Post => post(),
        Mcp => return None,
    })
}

fn post() -> Step<Next> {
    Step::new(
        "Постпроцессор",
        "Сверьте профиль и смещение WCS. Ctrl+S — копия .ccjob, не УП.",
        "Сохранить копию…",
        Next::Save,
    )
}

fn turning(page: Page) -> Option<Step<Next>> {
    use Page::*;
    Some(match page {
        Home => Step::new(
            "1 · Вал",
            "Измените Ø шейки кнопками − и +. Проверьте профиль на эскизе XZ.",
            "Заготовка",
            Next::Go(Fixture),
        ),
        Fixture => Step::new(
            "2 · Заготовка",
            "Сверьте диаметр и длину прутка, зажим и припуск на торце.",
            "Резец",
            Next::Go(Tool),
        ),
        Tool => Step::new(
            "3 · Резец",
            "Проверьте радиус вершины и зазор. Эскиз не учитывает державку.",
            "Режимы",
            Next::Go(Cut),
        ),
        Cut => Step::new(
            "4 · Режимы",
            "Задайте обороты, глубину и подачи в мм/об для черновых и чистовых проходов.",
            "Циклы",
            Next::Go(Paths),
        ),
        Paths => Step::new(
            "5 · Циклы",
            "Сравните на эскизе «Торец», «Черновая» и «Чистовая».",
            "Постпроцессор",
            Next::Go(Post),
        ),
        Post => post(),
        Construct | Stock | Mcp => return None,
    })
}

fn recording(frames: usize, playing: bool) -> Step<Next> {
    if frames < 2 {
        return Step::new(
            "Просмотр",
            if frames == 1 {
                "В записи один кадр. Для воспроизведения откройте другую папку записи."
            } else {
                "Запись… — папка записи. Ctrl+O — файл posted.json."
            },
            "Открыть запись…",
            Next::Recording,
        );
    }
    Step::new(
        "Кадры",
        "Шкала записи не зависит от черновика. ← / → — по кадрам, пробел — пуск и пауза.",
        if playing {
            "Пауза"
        } else {
            "Воспроизвести"
        },
        Next::Play,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfaces;
    use Page::*;
    use std::sync::Arc;

    fn plate() -> Job {
        Job::new(Arc::new(
            surfaces::recognize(&surfaces::demo().meshes).unwrap(),
        ))
    }

    fn action(job: &Job, page: Page) -> Option<Next> {
        milling(job, page, View::Part, false).map(|s| s.action)
    }

    #[test]
    fn plate_routes_to_build_then_stock_and_copy_and_follows_undo() {
        let mut job = plate();
        for (page, target) in [
            (Home, Tool),
            (Tool, Cut),
            (Cut, Paths),
            (Fixture, Paths),
            (Construct, Paths),
        ] {
            assert_eq!(action(&job, page), Some(Next::Go(target)));
        }
        assert_eq!(
            milling(&job, Cut, View::Part, true).unwrap().action,
            Next::Help
        );
        assert_eq!(action(&job, Mcp), None);
        assert_eq!(action(&job, Paths), Some(Next::Build));
        job.apply(Command::Build).unwrap();
        assert_eq!(action(&job, Paths), Some(Next::Go(Stock)));
        assert_eq!(action(&job, Stock), Some(Next::Save));
        job.apply(Command::Undo).unwrap();
        assert_eq!(action(&job, Stock), Some(Next::Go(Paths)));
        assert_eq!(action(&job, Paths), Some(Next::Build));
    }

    #[test]
    fn correct_the_selection_before_offering_a_planar_build() {
        let mut job = plate();
        let first = job.setup.face.unwrap();
        let side = job.part.faces.iter().position(|face| !face.eligible);
        job.apply(Command::Select(side)).unwrap();
        assert_eq!(action(&job, Paths), Some(Next::Face(first)));
        job.apply(Command::Select(Some(first))).unwrap();
        let tool = tooling::tools().iter().position(|row| !row.flat).unwrap();
        let preset = tooling::preset(tool, job.setup.cut.material).unwrap();
        job.apply(Command::Cut(preset)).unwrap();
        assert_eq!(action(&job, Paths), Some(Next::Go(Tool)));
        assert_eq!(action(&job, Tool), Some(Next::Help));

        let mut part = surfaces::recognize(&surfaces::demo().meshes).unwrap();
        for face in &mut part.faces {
            face.eligible = false;
        }
        assert_eq!(action(&Job::new(Arc::new(part)), Home), Some(Next::Import));
    }

    #[test]
    fn multi_axis_routes_to_inspection_without_replacing_an_existing_profile() {
        let mut job = plate();
        for axes in [Axes::Four, Axes::Indexed, Axes::Five] {
            job.apply(Command::Axes(axes)).unwrap();
            assert_eq!(action(&job, Stock), Some(Next::Go(Paths)));
            assert_eq!(action(&job, Home), Some(Next::Go(Paths)));
            assert_eq!(
                action(&job, Paths),
                Some(if axes == Axes::Five {
                    Next::Ironmac
                } else {
                    Next::Go(Post)
                })
            );
        }
        assert_eq!(action(&job, Post), Some(Next::Ironmac));
        let profile = Profile::for_pair(Pair::HncReview).step(1).unwrap();
        job.apply(Command::Profile(profile)).unwrap();
        assert_eq!(action(&job, Paths), Some(Next::Go(Post)));
        assert_eq!(action(&job, Post), None);
        for view in [View::Table, View::Machine] {
            assert!(milling(&job, Home, view, false).is_none());
        }
        assert_eq!(job.setup.profile, profile);
    }

    #[test]
    fn guidance_does_not_duplicate_existing_commands() {
        for action in [
            Next::Build,
            Next::Save,
            Next::ToggleMap,
            Next::Recording,
            Next::Help,
            Next::Play,
            Next::Import,
        ] {
            assert!(!action.needs_button());
        }
        for action in [Next::Go(Tool), Next::Face(0), Next::Ironmac] {
            assert!(action.needs_button());
        }
    }

    #[test]
    fn lathe_and_recording_offer_only_their_own_commands() {
        for (page, target) in [
            (Home, Fixture),
            (Fixture, Tool),
            (Tool, Cut),
            (Cut, Paths),
            (Paths, Post),
        ] {
            assert_eq!(turning(page).unwrap().action, Next::Go(target));
        }
        assert_eq!(turning(Post).unwrap().action, Next::Save);
        assert!(turning(Mcp).is_none());
        assert!(turning(Stock).is_none());
        assert_eq!(recording(0, false).action, Next::Recording);
        assert_eq!(recording(1, false).action, Next::Recording);
        assert_eq!(recording(2, false).action, Next::Play);
        assert_eq!(recording(2, true).action, Next::Play);
    }
}
