//! Workholding and datum ribbon groups from the CamCraft desktop workbench brief.
use super::{Desktop, kit, ribbon::Page, workspace::button};
use crate::{
    mill::{Accessories, Command, Job},
    post::Axes,
};
use gpui::{prelude::*, *};
use kit::{Icon, col, group, row, small, strong, tile, tiles};

impl Desktop {
    pub(super) fn accessories_bar(
        &self,
        job: &Job,
        construction: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        if construction {
            references(job, self.compact, cx)
        } else {
            workholding(job, self.compact, cx)
        }
    }
}

#[derive(Clone, Copy)]
enum Switch {
    Plate,
    Jaws,
    Point,
    Axis,
    Plane,
    Outline,
}

impl Switch {
    fn change(self, mut a: Accessories) -> Accessories {
        match self {
            Self::Plate => {
                a.plate = !a.plate;
                a.jaws = false;
            }
            Self::Jaws => {
                a.plate = true;
                a.jaws = !a.jaws;
            }
            Self::Point => a.point = !a.point,
            Self::Axis => a.axis = !a.axis,
            Self::Plane => {
                a.plane = !a.plane;
                a.offset = 0.;
            }
            Self::Outline => a.outline = !a.outline,
        }
        a
    }

    fn control(self, job: &Job, compact: bool, cx: &mut Context<Desktop>) -> Stateful<Div> {
        let a = job.setup.accessories;
        let (label, glyph, active, hint) = match self {
            Self::Plate => (
                "Плита",
                Icon::Table,
                a.plate,
                "Снятие плиты снимает и губки",
            ),
            Self::Jaws => ("Губки", Icon::Fixture, a.jaws, "Две губки на опорной плите"),
            Self::Point => ("Центр", Icon::Point, a.point, "Центр площади грани"),
            Self::Axis => ("Ось", Icon::Axis, a.axis, "Нормаль через центр площади"),
            Self::Plane => ("Плоскость", Icon::Plane, a.plane, "Опорная плоскость грани"),
            Self::Outline => (
                "Контур",
                Icon::Section,
                a.outline,
                "Внешняя и внутренние границы",
            ),
        };
        let disabled = match self {
            Self::Plate | Self::Jaws => None,
            _ if job.setup.face.is_none() => Some("Сначала выберите грань детали"),
            Self::Outline => None,
            _ if job.datum.is_none() => Some("Не подтверждена плоскость грани"),
            _ => None,
        };
        let id = ("accessory-switch", self as usize);
        let base = if let Some(reason) = disabled {
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(format!("{label} · недоступно"))
                .aria_description(reason)
                .opacity(0.45)
        } else {
            let action = if active {
                "Убрать"
            } else {
                "Добавить"
            };
            let value = self.change(a);
            button(
                id,
                format!("{action}: {label}"),
                active,
                cx,
                move |d, w, cx| d.mill_command(Command::Accessories(value), w, cx),
            )
            .aria_description(hint)
        };
        let width = if matches!(self, Self::Plane) {
            82.
        } else if compact {
            56.
        } else {
            68.
        };
        tile(base, glyph, label, width, active)
    }
}

#[derive(Clone, Copy)]
enum Field {
    Thickness,
    Margin,
    Height,
    Depth,
    Clearance,
    Offset,
}

impl Field {
    fn value(self, a: &mut Accessories) -> (&'static str, &mut f64, f64) {
        match self {
            Self::Thickness => ("Толщина", &mut a.thickness, 1.),
            Self::Margin => ("Выпуск", &mut a.margin, 1.),
            Self::Height => ("Высота", &mut a.jaw_height, 0.5),
            Self::Depth => ("Глубина", &mut a.jaw_depth, 0.5),
            Self::Clearance => ("Отступ", &mut a.clearance, 0.5),
            Self::Offset => ("Сдвиг", &mut a.offset, 0.5),
        }
    }

    fn control(self, mut a: Accessories, cx: &mut Context<Desktop>) -> Div {
        let (label, number, step) = self.value(&mut a);
        let current = *number;
        let adjust = |positive: bool, cx: &mut Context<Desktop>| {
            let (key, sign, delta) = if positive {
                ("Увеличить", "+", step)
            } else {
                ("Уменьшить", "−", -step)
            };
            let mut value = a;
            *self.value(&mut value).1 = current + delta;
            button(
                (key, self as usize),
                format!("{key}: {label} на {step} мм, сейчас {current} мм"),
                false,
                cx,
                move |d, w, cx| d.mill_command(Command::Accessories(value), w, cx),
            )
            .px(px(0.))
            .w(px(25.))
            .h(px(28.))
            .child(sign)
        };
        row()
            .gap(px(3.))
            .h(px(28.))
            .child(small(label).w(px(58.)))
            .child(adjust(false, cx))
            .child(
                row()
                    .w(px(54.))
                    .h(px(26.))
                    .rounded(px(4.))
                    .justify_center()
                    .bg(rgb(kit::INPUT))
                    .child(strong(format!("{current}")).truncate()),
            )
            .child(adjust(true, cx))
    }
}

fn pair(top: Div, bottom: Div) -> Div {
    col().flex_shrink_0().gap(px(3.)).child(top).child(bottom)
}

fn check_status(job: &Job) -> (String, u32) {
    if job.setup.axes != Axes::Three || !job.setup.build {
        return ("Проверка при построении на 3 осях".into(), kit::WARN);
    }
    match job.motion {
        Some(m) if m.fixture_count > 0 => (
            format!("При построении проверено тел: {}", m.fixture_count),
            kit::SOFT,
        ),
        _ => ("Нет результата проверки оснастки".into(), kit::BAD),
    }
}

pub(super) fn fixture_scope(job: &Job) -> String {
    let target = if job.setup.accessories.jaws {
        "плиты и губок"
    } else {
        "плиты"
    };
    format!(
        "{}. Только габариты фрезы, хвостовика и патрона по траектории относительно {target}. \
         Станок, заготовка и надёжность зажима не проверяются.",
        check_status(job).0
    )
}

fn workholding(job: &Job, compact: bool, cx: &mut Context<Desktop>) -> Div {
    let a = job.setup.accessories;
    let controls = tiles()
        .child(Switch::Plate.control(job, compact, cx))
        .child(Switch::Jaws.control(job, compact, cx));
    let mut bar = row().flex_shrink_0().child(group("Крепление", controls));
    let Some([width, depth, opening]) = job.fixture_dimensions() else {
        if a.plate {
            return bar.child(group(
                "Оснастка",
                small("Не определены габариты плиты").text_color(rgb(kit::BAD)),
            ));
        }
        return bar.child(group(
            "Установ",
            pair(
                strong("Без оснастки"),
                small("Плита под деталью · губки вдоль Y"),
            ),
        ));
    };
    let (status, color) = check_status(job);
    let next = if job.setup.axes == Axes::Three {
        "К стратегиям"
    } else {
        "К осмотру граней"
    };
    let paths = button("fixture-paths", next, false, cx, |d, w, cx| {
        d.select_page(Page::Paths, w, cx)
    })
    .aria_description(fixture_scope(job))
    .child(next);
    bar = bar
        .child(group(
            if a.jaws {
                "Только плита и губки"
            } else {
                "Только плита"
            },
            col()
                .gap(px(1.))
                .child(
                    row()
                        .gap(px(4.))
                        .when(job.motion.is_some_and(|m| m.fixture_count > 0), |line| {
                            line.child(kit::sized_icon(Icon::Check, 14.))
                        })
                        .child(small(status).text_color(rgb(color))),
                )
                .child(small("Фреза, хвостовик и патрон по пути"))
                .child(paths),
        ))
        .child(group(
            "Плита · мм",
            pair(
                Field::Thickness.control(a, cx),
                Field::Margin.control(a, cx),
            ),
        ));
    if a.jaws {
        bar = bar
            .child(group(
                "Губки · мм",
                pair(Field::Height.control(a, cx), Field::Depth.control(a, cx)),
            ))
            .child(group(
                "От габарита по Y · мм",
                pair(
                    Field::Clearance.control(a, cx),
                    small(format!("Раствор {opening:.2} мм")),
                ),
            ));
    }
    if !compact || !a.jaws {
        bar = bar.child(group(
            "Размеры плиты",
            pair(
                strong(format!("{width:.2} × {depth:.2} мм")),
                small("Выпуск с каждой стороны"),
            ),
        ));
    }
    bar
}

fn references(job: &Job, compact: bool, cx: &mut Context<Desktop>) -> Div {
    let a = job.setup.accessories;
    let mut controls = tiles();
    for kind in [Switch::Point, Switch::Axis, Switch::Plane, Switch::Outline] {
        controls = controls.child(kind.control(job, compact, cx));
    }
    let mut bar = row()
        .flex_shrink_0()
        .child(group("По выбранной грани", controls));
    let Some(datum) = job.datum else {
        let reason = if job.setup.face.is_some() {
            "Плоскость не подтверждена · доступна граница"
        } else {
            "Выберите грань на детали или в браузере"
        };
        return bar.child(group("Привязка", small(reason).text_color(rgb(kit::WARN))));
    };
    let n = datum.normal;
    if a.plane {
        let location = if n.x == 0. && n.y == 0. {
            format!("Z = {:.3} мм", datum.center.z + n.z * a.offset)
        } else {
            "Вдоль нормали грани".into()
        };
        bar = bar.child(group(
            "Плоскость · мм",
            pair(Field::Offset.control(a, cx), small(location)),
        ));
    }
    let c = datum.center;
    bar = bar.child(group(
        "Центр площади · мм",
        pair(
            strong(format!("X {:.3}  Y {:.3}  Z {:.3}", c.x, c.y, c.z)),
            small("Может быть в отверстии · не точка резания"),
        ),
    ));
    if !compact || !a.plane {
        bar = bar.child(group(
            "Направление оси",
            pair(
                strong(format!("N ({:.3}; {:.3}; {:.3})", n.x, n.y, n.z)),
                small("Смена грани убирает построения"),
            ),
        ));
    }
    bar
}

#[cfg(test)]
mod tests {
    use super::{Accessories, Command, Field, Job, Switch, fixture_scope};
    use crate::surfaces;

    #[test]
    fn dependent_switches_never_leave_orphaned_jaws_or_plane_offsets() {
        let value = Switch::Jaws.change(Accessories::default());
        assert!(value.plate && value.jaws);
        assert_eq!(Switch::Plate.change(value), Accessories::default());
        let mut plane = Switch::Plane.change(value);
        *Field::Offset.value(&mut plane).1 = -3.;
        assert_eq!(Switch::Plane.change(plane), value);
    }

    #[test]
    fn fixture_result_belongs_only_to_the_built_path() {
        let part = surfaces::recognize(&surfaces::demo().meshes).unwrap();
        let mut job = Job::new(part.into());
        let plate = Switch::Plate.change(job.setup.accessories);
        job.apply(Command::Accessories(plate)).unwrap();
        assert!(!fixture_scope(&job).contains("проверено тел"));
        job.apply(Command::Build).unwrap();
        let checked = fixture_scope(&job);
        assert!(checked.contains("проверено тел: 1"));
        assert!(!checked.contains("губок"));
        job.apply(Command::Clearance(job.setup.clearance_mm + 1.))
            .unwrap();
        assert!(!fixture_scope(&job).contains("проверено тел"));
    }
}
