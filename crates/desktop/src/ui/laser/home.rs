//! Laser creation, operation order and sheet navigation from CamCraft's ribbon layout.
use super::*;
use photon_cam::Shape;

impl LaserPane {
    pub(super) fn home_bar(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let ready = self.can_edit();
        let empty = self
            .job
            .as_ref()
            .is_some_and(|job| job.doc().objects.is_empty());
        let files = kit::group(
            "Документ",
            pair()
                .child(
                    control(
                        "photon-open",
                        "Открыть Photon, SVG или PNG",
                        Cmd::Open,
                        ready,
                        cx,
                    )
                    .gap(px(5.))
                    .child(kit::icon(Icon::Open))
                    .child(if empty {
                        "Импорт…"
                    } else {
                        "Photon / SVG / PNG…"
                    }),
                )
                .child(
                    control("photon-demo", "Открыть пример", Cmd::Demo, ready, cx)
                        .gap(px(5.))
                        .child(kit::icon(Icon::Demo))
                        .child("Пример"),
                ),
        );
        let Some(job) = &self.job else {
            return row().child(files);
        };
        let mut bar = row()
            .child(kit::group(
                "Добавить",
                pair()
                    .child(
                        control(
                            "photon-rectangle",
                            "Добавить прямоугольник",
                            Cmd::Apply(Change::Add(Primitive::Rectangle)),
                            ready,
                            cx,
                        )
                        .gap(px(5.))
                        .when(!compact, |b| {
                            b.child(
                                div()
                                    .w(px(16.))
                                    .h(px(11.))
                                    .border_1()
                                    .border_color(rgb(SOFT)),
                            )
                        })
                        .child("Прямоугольник"),
                    )
                    .child(
                        control(
                            "photon-circle",
                            "Добавить круг",
                            Cmd::Apply(Change::Add(Primitive::Circle)),
                            ready,
                            cx,
                        )
                        .gap(px(5.))
                        .when(!compact, |b| {
                            b.child(
                                div()
                                    .size(px(14.))
                                    .rounded(px(7.))
                                    .border_1()
                                    .border_color(rgb(SOFT)),
                            )
                        })
                        .child("Круг"),
                    ),
            ))
            .child(self.modes(job, compact, cx));

        if let Some(op) = self.selected() {
            bar = bar
                .child(kit::group(
                    "Операция",
                    row().child(self.enabled_button(op, cx)),
                ))
                .child(self.order(job, op, cx));
        }
        bar.child(kit::group(
            "Вид",
            pair()
                .child(self.view_button(
                    "photon-browser",
                    "Браузер",
                    Icon::Browser,
                    Cmd::Browser,
                    self.browser,
                    cx,
                ))
                .child(self.view_button(
                    "photon-travels",
                    "Холостые",
                    Icon::Moves,
                    Cmd::Travels,
                    self.travels,
                    cx,
                )),
        ))
        .child(files)
    }

    fn modes(&self, job: &Job, compact: bool, cx: &mut Context<Self>) -> Div {
        let mode = self.selected().map(|op| op.mode);
        if mode == Some(Mode::Raster) {
            return kit::group(
                "Режим PNG",
                pair()
                    .child(strong("Растр").text_color(rgb(color(Mode::Raster))))
                    .child(small("Контур и рез недоступны")),
            );
        }
        let open = self
            .selected()
            .and_then(|op| job.doc().object(op.object_id))
            .is_some_and(|o| {
                matches!(&o.shape, Shape::Path { contours }
                if contours.iter().any(|c| !c.closed))
            });
        let mut tiles = kit::tiles();
        for (id, icon, kind, width) in [
            ("photon-engrave", Icon::Laser, Mode::Engrave, 60.),
            ("photon-cut", Icon::Cut, Mode::Cut, 47.),
            ("photon-fill", Icon::Fill, Mode::Fill, 64.),
        ] {
            let active = mode == Some(kind);
            let disabled = if mode.is_none() {
                Some("Сначала добавьте или выберите операцию")
            } else if open && kind == Mode::Fill {
                Some("Штриховка требует замкнутого контура")
            } else {
                None
            };
            let label = if compact && kind == Mode::Fill {
                "Штрих."
            } else {
                kind.ru()
            };
            let base = control(
                id,
                kind.ru(),
                Cmd::Apply(Change::Mode(kind)),
                self.can_edit() && disabled.is_none(),
                cx,
            )
            .aria_selected(active)
            .when_some(disabled, |b, reason| b.aria_description(reason));
            let width = if compact { width } else { width + 17. };
            tiles = tiles.child(kit::tile(base, icon, label, width, active));
        }
        kit::group(
            if open {
                "Контур не замкнут"
            } else {
                "Маркировка и рез"
            },
            tiles,
        )
    }

    pub(super) fn enabled_button(&self, op: &Operation, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = if op.enabled {
            "Отключить"
        } else {
            "Включить"
        };
        control(
            "photon-switch-operation",
            format!("{label} операцию №{} в плане", op.id),
            Cmd::Toggle(op.id),
            self.can_edit(),
            cx,
        )
        .aria_keyshortcuts("Space")
        .aria_toggled(op.enabled.into())
        .child(label)
    }

    fn order(&self, job: &Job, op: &Operation, cx: &mut Context<Self>) -> Div {
        let ops = &job.doc().operations;
        let earlier = ops.first().is_some_and(|first| first.id != op.id);
        let later = ops.last().is_some_and(|last| last.id != op.id);
        kit::group(
            "Порядок",
            pair()
                .child(
                    control(
                        "photon-earlier",
                        "Раньше в списке",
                        Cmd::Apply(Change::Move(-1)),
                        self.can_edit() && earlier,
                        cx,
                    )
                    .when(!earlier, |b| b.aria_description("Уже первая операция"))
                    .aria_keyshortcuts("Shift+ArrowUp")
                    .child("↑ Раньше"),
                )
                .child(
                    control(
                        "photon-later",
                        "Позже в списке",
                        Cmd::Apply(Change::Move(1)),
                        self.can_edit() && later,
                        cx,
                    )
                    .when(!later, |b| b.aria_description("Уже последняя операция"))
                    .aria_keyshortcuts("Shift+ArrowDown")
                    .child("↓ Позже"),
                ),
        )
    }

    fn view_button(
        &self,
        id: &'static str,
        label: &'static str,
        icon: Icon,
        cmd: Cmd,
        active: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        control(id, label, cmd, self.can_edit(), cx)
            .aria_toggled(active.into())
            .when(active, |b| b.bg(rgb(SELECTED)).text_color(rgb(SOFT)))
            .gap(px(5.))
            .child(kit::sized_icon(icon, 16.))
            .child(label)
    }
}
