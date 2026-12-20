//! Photon operation and offline controller settings from the native Editor and preflight APIs.
use super::{panels::swatch, status, *};
use photon_cam::Shape;

impl LaserPane {
    fn field(&self, job: &Job, field: Field, steps: bool, cx: &mut Context<Self>) -> Div {
        let (id, label) = field.details();
        let value = match field.value(job) {
            Ok(value) => value,
            Err(reason) => return row().child(small(reason).text_color(rgb(WARN))),
        };
        let nudge = |sign, mark: &'static str, cx: &mut Context<Self>| {
            control(
                format!("photon-step-{id}-{mark}"),
                format!("{label} {mark}"),
                Cmd::Step(field, sign),
                self.can_edit(),
                cx,
            )
            .w(px(24.))
            .px(px(0.))
            .text_size(px(16.))
            .child(mark)
        };
        let width = match field {
            Field::X | Field::Y => 36.,
            Field::Speed | Field::Power => 96.,
            Field::Passes | Field::Spacing => 63.,
            Field::Angle => 50.,
            _ => 81.,
        };
        row()
            .gap(px(3.))
            .flex_shrink_0()
            .child(small(label).w(px(width)))
            .when(steps, |r| r.child(nudge(-1., "−", cx)))
            .child(
                control(
                    format!("photon-value-{id}"),
                    format!("Ввести · {label} · {value}"),
                    Cmd::Edit(field),
                    self.can_edit(),
                    cx,
                )
                .w(px(86.))
                .px(px(5.))
                .bg(rgb(INPUT))
                .justify_end()
                .child(if field == Field::SMax {
                    value.to_string()
                } else {
                    Field::display(value)
                }),
            )
            .when(steps, |r| r.child(nudge(1., "+", cx)))
    }

    // Put the draft first, even when its source field was horizontally scrolled.
    pub(super) fn edit_bar(&self, edit: &Edit, cx: &mut Context<Self>) -> Div {
        let (_, label) = edit.field.details();
        row()
            .child(kit::group(
                "Точный ввод",
                pair()
                    .child(
                        row().gap(px(10.)).child(strong(label)).child(
                            row()
                                .id("photon-number")
                                .aria_label(format!("{label} · {}", edit.text))
                                .h(px(28.))
                                .w(px(218.))
                                .px(px(6.))
                                .rounded(px(4.))
                                .border_1()
                                .border_color(rgb(BLUE))
                                .bg(rgb(INPUT))
                                .justify_end()
                                .child(strong(format!("{}│", edit.text)).text_color(rgb(SOFT))),
                        ),
                    )
                    .child(small("Введите значение · точка или запятая · Del очистить")),
            ))
            .child(kit::group(
                "Правка",
                pair()
                    .child(
                        button("photon-commit", "Принять · Enter", Cmd::Commit, cx)
                            .aria_keyshortcuts("Enter")
                            .bg(rgb(kit::PRIMARY)),
                    )
                    .child(
                        button("photon-cancel", "Отмена · Esc", Cmd::Cancel, cx)
                            .aria_keyshortcuts("Escape"),
                    ),
            ))
    }

    pub(super) fn cut_bar(&self, job: &Job, compact: bool, cx: &mut Context<Self>) -> Div {
        let Some(op) = job.operation() else {
            return row().child(kit::group(
                "Параметры",
                pair()
                    .child(small("Для задания режима нужна операция."))
                    .child(
                        control(
                            "photon-empty-cut",
                            "Добавить фигуру или открыть рисунок",
                            Cmd::Page(Page::Home),
                            self.can_edit(),
                            cx,
                        )
                        .child("К созданию фигур"),
                    ),
            ));
        };
        let spacing = matches!(op.mode, Mode::Raster | Mode::Fill);
        let mut bar = row()
            .child(kit::group(
                "Операция",
                pair()
                    .child(
                        row()
                            .gap(px(6.))
                            .child(swatch(op.mode))
                            .child(strong(op.mode.ru())),
                    )
                    .child(self.enabled_button(op, cx)),
            ))
            .child(kit::group(
                "Режим",
                pair()
                    .child(self.field(job, Field::Speed, !compact || !spacing, cx))
                    .child(self.field(job, Field::Power, !compact || !spacing, cx)),
            ))
            .child(kit::group(
                "Проходы",
                pair()
                    .child(self.field(job, Field::Passes, !compact, cx))
                    .when(spacing, |d| {
                        d.child(self.field(job, Field::Spacing, !compact, cx))
                    })
                    .when(!spacing, |d| d.child(small("По контуру"))),
            ));
        if op.mode == Mode::Fill {
            bar = bar.child(kit::group(
                "Штриховка",
                pair()
                    .child(self.field(job, Field::Angle, !compact, cx))
                    .child(small("От +X против часовой")),
            ));
        }
        if let Some(obj) = job.doc().object(op.object_id)
            && matches!(obj.shape, Shape::Rect | Shape::Ellipse)
        {
            let circle = matches!(obj.shape, Shape::Ellipse) && obj.size[0] == obj.size[1];
            let dimensions = if circle {
                pair()
                    .child(self.field(job, Field::Diameter, !compact, cx))
                    .child(small("Круг"))
            } else {
                pair()
                    .child(self.field(job, Field::Width, !compact, cx))
                    .child(self.field(job, Field::Height, !compact, cx))
            };
            bar = bar
                .child(kit::group(
                    "Нижний левый угол",
                    pair()
                        .child(self.field(job, Field::X, !compact, cx))
                        .child(self.field(job, Field::Y, !compact, cx)),
                ))
                .child(kit::group("Размер объекта", dimensions));
        }
        if let Some(preset) = &op.preset_provenance {
            bar = bar.child(kit::group(
                "Пресет",
                pair()
                    .child(strong(preset.id.clone()))
                    .child(small(format!("Редакция {}", preset.revision))),
            ));
        }
        bar
    }

    pub(super) fn post_bar(&self, job: &Job, cx: &mut Context<Self>) -> Div {
        let target = |id: &'static str, choice, cx: &mut Context<Self>| {
            let name = status::profile(choice);
            let active = choice == job.target;
            control(
                id,
                format!("Проверять для {name}"),
                Cmd::Apply(Change::Target(choice)),
                self.can_edit(),
                cx,
            )
            .aria_selected(active)
            .when(active, |b| {
                b.bg(rgb(SELECTED))
                    .border_color(rgb(BLUE))
                    .text_color(rgb(SOFT))
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .child(name)
        };
        let controller = match job.target {
            Target::Grbl => kit::group(
                "Шкала мощности",
                pair()
                    .child(self.field(job, Field::SMax, true, cx))
                    .child(small("Сверьте $30 и лазерный режим $32 = 1")),
            ),
            Target::Ruida => {
                let layers = job.doc().operations.iter().filter(|op| op.enabled).count();
                kit::group(
                    "Профиль RD",
                    pair()
                        .child(strong(format!("Слои: {layers} / 32 · только вектор")))
                        .child(small("Ноль контроллера слева сверху")),
                )
            }
        };
        row()
            .child(kit::group(
                "Профиль проверки",
                pair()
                    .child(target("photon-grbl", Target::Grbl, cx))
                    .child(target("photon-ruida", Target::Ruida, cx)),
            ))
            .child(kit::group(
                "Рабочее поле",
                pair()
                    .child(self.field(job, Field::BedX, true, cx))
                    .child(self.field(job, Field::BedY, true, cx)),
            ))
            .child(controller)
            .when_some(job.doc().machine_profile.as_ref(), |bar, label| {
                bar.child(kit::group(
                    "Профиль документа",
                    pair()
                        .child(strong(label.clone()))
                        .child(small("Метка из файла")),
                ))
            })
    }
}
