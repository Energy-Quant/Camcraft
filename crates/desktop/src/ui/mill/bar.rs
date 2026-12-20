//! Docked milling commands from the CamCraft Ribbon brief and GPUI's public controls.
use super::*;
use fields::number;
use kit::{Icon, col, group, row, sized_icon, small, tile, tiles};

impl Desktop {
    pub(in crate::ui) fn milling_bar(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let cut = job.setup.cut;
        let bar = row().flex_shrink_0();
        match self.page {
            Page::Home => bar
                .child(self.mill_axes(job, cx))
                .child(self.mill_operation(cx))
                .when(
                    !matches!(layout::correction(job), Some((Page::Home, _))),
                    |bar| bar.child(self.mill_paths(job, cx)),
                )
                .child(self.mill_info(job, cx))
                .child(self.mill_view(job, cx))
                .when(!self.compact, |bar| {
                    bar.child(readout(
                        "Режимы резания",
                        format!("ap {}   ·   ae {} мм", number(cut.ap), number(cut.ae)),
                        job.rates.as_ref().map_or_else(
                            |_| "Нет подачи".into(),
                            |r| format!("F {:.1} мм/мин", r.feed),
                        ),
                    ))
                }),
            Page::Tool => {
                let catalog = pair(
                    self.selector(Choice::Tool, cut, cx),
                    self.selector(Choice::Holder, cut, cx),
                );
                let next = tiles().child(self.assembly_tile(job, cx));
                let mut bar = bar
                    .child(group("Инструмент и патрон HSK-A63", catalog))
                    .child(self.numeric_pair("Сборка", [Field::Stickout, Field::Teeth], cut, cx))
                    .child(group("Операция", next))
                    .child(self.mill_info(job, cx));
                if let Some(tool) = tooling::tools().get(cut.tool) {
                    bar = bar.child(readout(
                        "Геометрия инструмента",
                        tool.kind.clone(),
                        format!("Хвостовик Ø{}   ·   Кромка {} мм", tool.shank, tool.flute),
                    ));
                }
                bar.when(!self.compact, |bar| bar.child(feeds(job)))
            }
            Page::Cut => {
                let stock = pair(
                    self.selector(Choice::Material, cut, cx),
                    self.selector(Choice::Coolant, cut, cx),
                );
                bar.child(group("Материал и СОЖ", stock))
                    .child(self.numeric_pair(
                        "Скорость и подача",
                        [Field::Speed, Field::Chip],
                        cut,
                        cx,
                    ))
                    .child(self.numeric_pair("Слой и шаг", [Field::Axial, Field::Radial], cut, cx))
                    .child(self.numeric_pair(
                        "Параметры подачи",
                        [Field::Teeth, Field::Plunge],
                        cut,
                        cx,
                    ))
                    .child(self.mill_info(job, cx))
                    .when(!self.compact, |bar| bar.child(feeds(job)))
            }
            _ => bar,
        }
    }

    fn mill_axes(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let width = if self.compact { 46. } else { 52. };
        let mut tabs = tiles()
            .id("mill-axes")
            .role(Role::TabList)
            .aria_label("Оси фрезерования");
        for (i, axes) in Axes::ALL.iter().copied().enumerate() {
            let active = job.setup.axes == axes;
            tabs = tabs.child(
                button(
                    ("mill-axis", i),
                    axes.label(),
                    active,
                    cx,
                    move |d, w, cx| d.mill_command(Command::Axes(axes), w, cx),
                )
                .role(Role::Tab)
                .aria_selected(active)
                .aria_description("Смена осей сбросит профиль постпроцессора и уберёт проходы.")
                .h(px(28.))
                .w(px(width))
                .px(px(0.))
                .text_size(px(12.))
                .when(active, |t| t.border_1().border_color(rgb(kit::BLUE)))
                .child(axes.label()),
            );
        }
        let profile = job.setup.profile.label();
        let post = button(
            "mill-post",
            format!("Постпроцессор: {profile}"),
            false,
            cx,
            |d, w, cx| d.select_page(Page::Post, w, cx),
        )
        .h(px(28.))
        .w(px(width * 4. + 9.))
        .bg(rgb(kit::HEAD))
        .child(sized_icon(Icon::Post, 16.))
        .child(div().flex_1().min_w_0().truncate().child(profile))
        .child("›");
        group("Оси · смена сбросит пост", pair(tabs, post))
    }

    fn mill_operation(&self, cx: &mut Context<Self>) -> Div {
        let open = self.draft.expanded(self.page) == Some(Extra::Face);
        let face = button(
            "face",
            "Выбор и размеры грани",
            open,
            cx,
            |d, w, cx| d.run_mill(Cmd::Toggle(Extra::Face), w, cx),
        )
        .aria_expanded(open);
        group(
            "Геометрия",
            tiles().child(tile(face, Icon::Face, "Грань", 62., open)),
        )
    }

    pub(in crate::ui) fn mill_paths(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        // Face recognition puts the eligible face first.
        if job.part.open_body.is_some()
            || (job.setup.axes == Axes::Three
                && !job.part.faces.first().is_some_and(|f| f.eligible))
        {
            return group(
                "Геометрия",
                row().child(small("Исправьте модель · Ctrl+O").text_color(rgb(kit::WARN))),
            );
        }
        let width = px(if self.compact { 106. } else { 122. });
        let inspect = job.setup.axes != Axes::Three;
        let strategies = self.page == Page::Paths;
        let build = if let Some(blocked) = job.plan().blocker()
            && let Some(operation) = job.plan().operations.get(blocked)
        {
            let label = format!("К {:03}", (blocked + 1) * 10);
            let id = operation.id;
            button("mill-blocker", label.clone(), false, cx, move |d, w, cx| {
                d.mill_command(Command::Activate(id), w, cx)
            })
            .aria_description("Предыдущая операция ещё не построена")
            .bg(rgb(kit::PRIMARY))
            .font_weight(FontWeight::SEMIBOLD)
            .child(label)
        } else if job.setup.build && !inspect {
            button(
                "erase",
                "Убрать проходы",
                false,
                cx,
                |d, w, cx| d.mill_command(Command::Clear, w, cx),
            )
            .child("Убрать проходы")
        } else if let Some((page, reason)) = layout::correction(job) {
            let label = match page {
                Page::Paths => "Осмотр граней",
                Page::Tool => "Инструмент",
                Page::Cut => "Режимы",
                _ => "Выбор грани",
            };
            button("mill-resolve", label, false, cx, move |d, w, cx| {
                d.select_page(page, w, cx);
                if page == Page::Home && d.page == page {
                    d.run_mill(Cmd::Toggle(Extra::Face), w, cx);
                }
            })
            .aria_description(reason)
            .child(label)
        } else {
            button(
                if strategies {
                    "strategy-build"
                } else {
                    "build"
                },
                "Построить проходы",
                false,
                cx,
                |d, w, cx| d.mill_command(Command::Build, w, cx),
            )
            .aria_keyshortcuts("Enter")
            .bg(rgb(kit::PRIMARY))
            .font_weight(FontWeight::SEMIBOLD)
            .when(!self.compact, |b| b.child(sized_icon(Icon::Build, 15.)))
            .child("Построить ↵")
        }
        .w(width)
        .h(px(28.))
        .px(px(2.))
        .text_size(px(12.));
        if strategies
            && job.setup.build
            && let Some(m) = job.motion
        {
            let count = row()
                .h(px(28.))
                .justify_center()
                .child(small(format!("Ходов: {}", m.moves)));
            return group("Траектория", pair(build, count));
        }
        group(
            if inspect {
                "Ориентация"
            } else {
                "Проходы"
            },
            row().child(build),
        )
    }

    fn mill_info(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let panel = self.draft.expanded(self.page);
        let open = panel == Some(Extra::Details);
        let width = px(if self.compact { 120. } else { 132. });
        let label = match (self.page, &job.rates) {
            (Page::Tool, Ok(r)) => format!("Длина {:.1} мм", r.total_length),
            (Page::Cut, Ok(r)) => format!("{:.0} об/мин", r.rpm),
            _ => dimensions(job),
        };
        let summary = button(
            "mill-details",
            format!("Сводка операции: {label}"),
            open,
            cx,
            |d, w, cx| d.run_mill(Cmd::Toggle(Extra::Details), w, cx),
        )
        .aria_expanded(open)
        .w(width)
        .h(px(28.))
        .px(px(4.))
        .text_size(px(12.))
        .child(div().min_w_0().truncate().child(label))
        .child(if open { "▴" } else { "▾" });
        let total = self.advisory_count(job);
        let warnings_open = panel == Some(Extra::Warnings);
        let warnings = button(
            "mill-warnings",
            format!("Замечания: {total}"),
            warnings_open,
            cx,
            |d, w, cx| d.run_mill(Cmd::Toggle(Extra::Warnings), w, cx),
        )
        .aria_expanded(warnings_open)
        .w(width)
        .h(px(28.))
        .px(px(4.))
        .text_size(px(12.))
        .when(total > 0, |b| b.text_color(rgb(kit::WARN)))
        .child(format!("Замечания · {total}"))
        .child(if warnings_open { "▴" } else { "▾" });
        group("Сводка", pair(summary, warnings))
    }

    fn assembly_tile(&self, job: &Job, cx: &mut Context<Self>) -> Stateful<Div> {
        let active = job.assembly_visible();
        let (label, hint) = if active {
            ("Деталь", "Вернуться к детали")
        } else {
            ("Осмотр", "Осмотр сборки в 3D")
        };
        let inspect = button("isolate", hint, active, cx, |d, w, cx| {
            d.run_mill(Cmd::Assembly, w, cx)
        })
        .aria_toggled(active.into())
        .aria_keyshortcuts("B");
        tile(inspect, Icon::Path, label, 58., active)
    }

    fn mill_view(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let browser = button("tree", "Браузер", self.browser, cx, |d, w, cx| {
            d.act(Action::Browser, w, cx)
        })
        .aria_toggled(self.browser.into());
        let demo = button(
            "mill-demo",
            "Пример детали",
            false,
            cx,
            |d, w, cx| d.demo(w, cx),
        )
        .aria_keyshortcuts("F8");
        group(
            "Модель",
            tiles()
                .child(self.assembly_tile(job, cx))
                .child(tile(browser, Icon::Browser, "Браузер", 62., self.browser))
                .child(tile(demo, Icon::Demo, "Пример", 58., false)),
        )
    }
}

fn pair(first: impl IntoElement, second: impl IntoElement) -> Div {
    col().flex_shrink_0().gap(px(3.)).child(first).child(second)
}

fn dimensions(job: &Job) -> String {
    let diameter = tooling::tools()
        .get(job.setup.cut.tool)
        .map_or_else(|| "—".into(), |t| number(t.diameter));
    let z = job
        .setup
        .face
        .and_then(|i| job.part.faces.get(i))
        .map_or_else(|| "—".into(), |f| number(f.z));
    format!("Ø{diameter} · Z {z} мм")
}

fn readout(title: &'static str, top: String, bottom: String) -> Div {
    group(
        title,
        pair(
            row()
                .h(px(28.))
                .justify_center()
                .child(small(top).text_color(rgb(kit::TEXT))),
            row()
                .h(px(28.))
                .justify_center()
                .child(small(bottom).text_color(rgb(kit::TEXT))),
        ),
    )
}

fn feeds(job: &Job) -> Div {
    match &job.rates {
        Ok(r) => readout(
            "Подача, мм/мин",
            format!("Рабочая {:.1}", r.feed),
            format!("Врезание {:.1}", r.plunge),
        ),
        Err(_) => div(),
    }
}
