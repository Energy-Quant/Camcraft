//! Transient ribbon details based on CamCraft's recognized faces, catalog and rate estimates.
use super::*;
use kit::{col, row, small, strong};

impl Desktop {
    pub(in crate::ui) fn mill_extra(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let Some(panel) = self.draft.expanded(self.page) else {
            return div();
        };
        let (title, hint, content) = match panel {
            Extra::Options(which) => (
                which.info(job.setup.cut).0,
                format!("{}   ↑ ↓ — выбор, Enter — принять", which.hint()),
                self.mill_options(which, job.setup.cut, cx),
            ),
            Extra::Face => (
                "Геометрия грани",
                "Выберите верхнюю плоскость в браузере или на модели.".into(),
                scroll("mill-geometry", geometry(job)),
            ),
            Extra::Details => (
                "Сводка операции",
                format!(
                    "{}   ·   {}",
                    job.setup.axes.label(),
                    job.setup.profile.label()
                ),
                scroll("mill-details", details(job, self.page)),
            ),
            Extra::Warnings => (
                "Замечания",
                format!(
                    "{}   ·   Полной проверки станка нет.",
                    self.advisory_count(job)
                ),
                scroll("mill-warning-list", self.mill_warnings(job)),
            ),
        };
        col()
            .flex_shrink_0()
            .bg(rgb(kit::HEAD))
            .border_b_1()
            .border_color(rgb(kit::LINE))
            .pb(px(4.))
            .child(
                row()
                    .id("mill-extra")
                    .role(Role::Group)
                    .aria_label(title)
                    .gap(px(12.))
                    .px(px(12.))
                    .min_h(px(34.))
                    .child(strong(title).flex_shrink_0())
                    .child(small(hint).flex_1().min_w_0().whitespace_normal())
                    .child(
                        button(
                            "mill-dismiss",
                            "Закрыть подробности",
                            false,
                            cx,
                            |d, w, cx| d.run_mill(Cmd::Cancel, w, cx),
                        )
                        .aria_keyshortcuts("Escape")
                        .child("Закрыть · Esc"),
                    ),
            )
            .child(content)
    }

    pub(super) fn advisory_count(&self, job: &Job) -> usize {
        let notes = self.summary.as_ref().map_or(0, |s| s.notes.len());
        notes.saturating_add(job.rates.as_ref().map_or(0, |r| r.warnings.len()))
    }

    fn mill_warnings(&self, job: &Job) -> Div {
        let mut list = col().gap(px(5.));
        if self.advisory_count(job) == 0 {
            return list.child(small("Нет дополнительных замечаний."));
        }
        if let Some(summary) = &self.summary {
            for note in &summary.notes {
                list = list.child(small(note.clone()).text_color(rgb(kit::WARN)));
            }
        }
        if let Ok(rates) = &job.rates {
            for warning in &rates.warnings {
                list = list.child(small(warning.clone()).text_color(rgb(kit::TEXT)));
            }
        }
        list
    }
}

fn scroll(id: &'static str, content: Div) -> Div {
    col().flex_shrink_0().child(
        div().id(id).max_h(px(156.)).overflow_y_scroll().child(
            content
                .flex_shrink_0()
                .whitespace_normal()
                .px(px(12.))
                .py(px(4.)),
        ),
    )
}

fn fact(name: &'static str, value: String) -> Div {
    row()
        .min_h(px(22.))
        .gap(px(6.))
        .child(small(name).w(px(124.)).flex_shrink_0())
        .child(div().flex_1().min_w_0().child(value))
}

fn geometry(job: &Job) -> Div {
    let Some((ix, face)) = job
        .setup
        .face
        .and_then(|i| job.part.faces.get(i).map(|f| (i, f)))
    else {
        return col().child(small("Грань не выбрана.").text_color(rgb(kit::WARN)));
    };
    let tilt = face.normal[2].abs().clamp(0., 1.).acos().to_degrees();
    let mut panel = col()
        .child(fact(
            "Выбор",
            format!(
                "Тело {}   /   Грань {}   ·   {}",
                face.body.saturating_add(1),
                ix.saturating_add(1),
                if face.eligible {
                    "Верхняя"
                } else {
                    "Только осмотр"
                },
            ),
        ))
        .child(fact(
            "Размеры",
            format!(
                "Площадь {:.2} мм²   ·   Z макс. {:.3} мм   ·   Наклон к XY {tilt:.2}°",
                face.area, face.z,
            ),
        ))
        .child(fact(
            "Внутренние контуры",
            format!("{}   ·   Ограничивают проходы центра фрезы.", face.holes,),
        ));
    if !face.eligible {
        panel = panel.child(small(face.reason.clone()).text_color(rgb(kit::WARN)));
    }
    panel
}

fn details(job: &Job, page: Page) -> Div {
    let c = job.setup.cut;
    let mut panel = col();
    if page == Page::Home {
        if let Some(i) = job.setup.face
            && let Some(face) = job.part.faces.get(i)
        {
            panel = panel.child(fact(
                "Грань",
                format!(
                    "Тело {}   /   Грань {}   ·   Z макс. {:.3} мм   ·   Площадь {:.2} мм²",
                    face.body.saturating_add(1),
                    i.saturating_add(1),
                    face.z,
                    face.area,
                ),
            ));
        }
        panel = if let Some(reason) = layout::build_blocker(job) {
            panel.child(small(reason).text_color(rgb(kit::WARN)))
        } else {
            panel.child(fact("Стратегия", job.setup.strategy.label().into()))
        };
        if let Some(m) = job.motion {
            let [cut, links, plunge] = crate::ui::strategies::motion_lines(job, m);
            panel = panel
                .child(fact("Рабочие отрезки", cut))
                .child(fact(
                    "Холостые ходы",
                    format!("{links} · Z переходов {:.3} мм", m.safe_z),
                ))
                .child(fact("Врезания", plunge))
                .child(small(format!(
                    "Ходов: {} · проверено коробов оснастки: {} · время цикла не рассчитано",
                    m.moves, m.fixture_count
                )));
        }
    }
    if let Some(t) = tooling::tools().get(c.tool) {
        panel = panel.child(fact(
            "Инструмент",
            format!(
                "{}   ·   {}   ·   Ø{} мм   ·   Хвостовик Ø{} мм   ·   Кромка {} мм",
                t.name, t.kind, t.diameter, t.shank, t.flute,
            ),
        ));
    }
    panel = panel
        .child(fact(
            "Патрон HSK-A63",
            format!(
                "{}   ·   Вылет {} мм",
                Choice::Holder.text(c.holder),
                c.stickout,
            ),
        ))
        .child(fact(
            "Резание",
            format!(
                "{}   ·   {}   ·   Зубья {}   ·   Vc {} м/мин   ·   fz {} мм/зуб",
                Choice::Material.text(c.material),
                Choice::Coolant.text(c.coolant),
                c.teeth,
                c.vc,
                c.fz,
            ),
        ))
        .child(fact(
            "Слой и шаг",
            format!(
                "ap {} мм над плоскостью детали   ·   ae {} мм между рядами, макс.",
                c.ap, c.ae,
            ),
        ));
    match &job.rates {
        Ok(rates) => {
            panel = panel.child(fact("Расчёт", format!(
                "Шпиндель {:.0} об/мин   ·   Подача {:.1} мм/мин   ·   Врезание {:.1} мм/мин   ·   Длина сборки {:.1} мм",
                rates.rpm, rates.feed, rates.plunge, rates.total_length,
            )));
            if let Some(load) = &rates.load {
                panel = panel
                    .child(fact(
                        "Боковое резание",
                        format!(
                            "Съём {:.2} см³/мин   ·   Привод {:.3} кВт   ·   На фрезе {:.3} Н·м",
                            load.cm3_min, load.drive_kw, load.torque_nm,
                        ),
                    ))
                    .child(small(
                        "Оценка при постоянных ap и ae, КПД 80 %. Не учитывает остаток на бруске.",
                    ));
            }
        }
        Err(e) => panel = panel.child(small(e.clone()).text_color(rgb(kit::BAD))),
    }
    panel
}
