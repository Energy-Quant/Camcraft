//! Turning commands for CamCraft's task ribbon, using the desktop's accessible GPUI buttons.
use super::*;
use kit::{group, tile, tiles};

#[derive(Clone, Copy)]
enum Field {
    StockDiameter,
    StockLength,
    Grip,
    FaceStock,
    Body,
    BodyLength,
    Neck,
    NeckLength,
    Nose,
    Clearance,
    Depth,
    Leave,
    RoughFeed,
    FinishFeed,
    Rpm,
}

impl Field {
    fn entry(self, s: &mut Setup) -> (&'static str, &mut f64, f64) {
        match self {
            Self::StockDiameter => ("Ø прутка", &mut s.stock_diameter, 1.),
            Self::StockLength => ("Длина", &mut s.stock_length, 2.),
            Self::Grip => ("Зажим", &mut s.grip, 1.),
            Self::FaceStock => ("Торец +Z", &mut s.face_stock, 0.1),
            Self::Body => ("Ø корпуса", &mut s.body_diameter, 1.),
            Self::BodyLength => ("Общая L", &mut s.length, 1.),
            Self::Neck => ("Ø шейки", &mut s.neck_diameter, 1.),
            Self::NeckLength => ("L шейки", &mut s.neck_length, 1.),
            Self::Nose => ("Радиус R", &mut s.nose_radius, 0.1),
            Self::Clearance => ("Зазор", &mut s.clearance, 0.5),
            Self::Depth => ("Глубина ap", &mut s.depth, 0.05),
            Self::Leave => ("На чист.", &mut s.leave, 0.05),
            Self::RoughFeed => ("Черн. / торец", &mut s.rough_feed, 0.01),
            Self::FinishFeed => ("Чистовая", &mut s.finish_feed, 0.01),
            Self::Rpm => ("об/мин", &mut s.rpm, 50.),
        }
    }

    fn step(self, s: &mut Setup, sign: f64) {
        let (_, value, step) = self.entry(s);
        *value = ((*value + sign * step) * 1000.).round() / 1000.;
    }
}

// Read the current setup at activation, not the possibly older one on the screen.
fn edit(d: &mut Desktop, cx: &mut Context<Desktop>, change: impl FnOnce(&mut Setup)) {
    if !d.turn_active || d.dialog || d.pending.is_some() {
        return;
    }
    if let Some(job) = d.turn.as_mut() {
        let mut setup = job.setup;
        change(&mut setup);
        d.notice = job
            .apply(setup)
            .err()
            .map(|e| format!("Изменение отклонено. {e}"));
        cx.notify();
    }
}

fn number(field: Field, mut s: Setup, cx: &mut Context<Desktop>) -> Div {
    let (name, value, step) = field.entry(&mut s);
    let stepper = |id: &'static str,
                   sign,
                   verb: &'static str,
                   symbol: &'static str,
                   cx: &mut Context<Desktop>| {
        button(
            (id, field as usize),
            format!("{verb} «{name}» на {step}. Сейчас {value}"),
            false,
            cx,
            move |d, _, c| edit(d, c, |s| field.step(s, sign)),
        )
        .w(px(26.))
        .h(px(26.))
        .px(px(0.))
        .text_size(px(15.))
        .child(symbol)
    };
    row()
        .w_full()
        .h(px(28.))
        .gap(px(2.))
        .child(small(name).flex_1())
        .child(stepper("turn-minus", -1., "Уменьшить", "−", cx))
        .child(
            div()
                .w(px(54.))
                .h(px(26.))
                .rounded(px(3.))
                .bg(rgb(kit::INPUT))
                .line_height(px(26.))
                .text_center()
                .child(value.to_string()),
        )
        .child(stepper("turn-plus", 1., "Увеличить", "+", cx))
}

fn pair(title: &'static str, fields: [Field; 2], s: Setup, cx: &mut Context<Desktop>) -> Div {
    let [a, b] = fields;
    group(
        title,
        col()
            .w(px(198.))
            .gap(px(2.))
            .child(number(a, s, cx))
            .child(number(b, s, cx)),
    )
}

fn info(
    title: &'static str,
    first: impl Into<SharedString>,
    second: impl Into<SharedString>,
) -> Div {
    group(
        title,
        col()
            .px(px(5.))
            .gap(px(7.))
            .child(strong(first))
            .child(small(second)),
    )
}

fn cycles(current: Cycle, cx: &mut Context<Desktop>) -> Div {
    let mut choices = tiles();
    for (cycle, glyph, width) in [
        (Cycle::All, Icon::Path, 50.),
        (Cycle::Face, Icon::Face, 56.),
        (Cycle::Rough, Icon::Rough, 76.),
        (Cycle::Finish, Icon::Finish, 76.),
    ] {
        let selected = current == cycle;
        let id = ("turn-cycle", cycle as usize);
        let base = if selected {
            div()
                .id(id)
                .role(Role::Status)
                .aria_label(format!("Выбрано: {}", cycle.scope()))
        } else {
            button(id, cycle.scope(), false, cx, move |d, _, c| {
                edit(d, c, |s| s.cycle = cycle)
            })
        };
        choices = choices.child(tile(base, glyph, cycle.label(), width, selected));
    }
    group("Циклы эскиза", choices)
}

pub(super) fn bar(
    job: &Job,
    page: Page,
    compact: bool,
    browser: bool,
    cx: &mut Context<Desktop>,
) -> Div {
    use Field::*;
    let s = job.setup;
    let bar = row().flex_shrink_0().text_size(px(12.)).whitespace_nowrap();
    let depth = |cx: &mut Context<Desktop>| pair("По радиусу и Z · мм", [Depth, Leave], s, cx);
    let tool = |cx: &mut Context<Desktop>| pair("Вершина и зазор · мм", [Nose, Clearance], s, cx);
    let bar = match page {
        Page::Home => bar
            .child(pair("Вал · мм", [Body, BodyLength], s, cx))
            .child(pair("Шейка · мм", [Neck, NeckLength], s, cx))
            .when(!browser, |bar| bar.child(cycles(s.cycle, cx)))
            .when(!browser && !compact, |bar| {
                bar.child(info(
                    "Режимы",
                    format!("{} об/мин · ap {} мм", s.rpm, s.depth),
                    format!("Вершина R{} мм", s.nose_radius),
                ))
            }),
        Page::Tool => bar
            .child(tool(cx))
            .child(info(
                "Геометрия эскиза",
                format!("Галтели R{} мм", s.nose_radius),
                format!("Глубина ap ≤ {:.2} мм", 2. * s.nose_radius),
            ))
            .child(info(
                "Ограничение",
                "Только круг вершины",
                "Без корпуса и державки",
            )),
        Page::Cut => bar
            .child(depth(cx))
            .child(pair("Подача · мм/об", [RoughFeed, FinishFeed], s, cx))
            .child(group(
                "Постоянные обороты",
                col()
                    .w(px(166.))
                    .gap(px(3.))
                    .child(number(Rpm, s, cx))
                    .child(small(format!("На прутке {:.1} м/мин", s.surface_speed()))),
            ))
            .child(info(
                "Подача · мм/мин",
                format!("Черн. / торец {:.1}", s.rough_feed * s.rpm),
                format!("Чистовая {:.1}", s.finish_feed * s.rpm),
            )),
        Page::Fixture => bar
            .child(pair("Пруток · мм", [StockDiameter, StockLength], s, cx))
            .child(pair("Установка · мм", [Grip, FaceStock], s, cx))
            .child(info(
                "Зона зажима",
                format!("Граница Z {:.1} мм", s.jaw_z()),
                format!("До уступа {:.1} мм", -s.length - s.jaw_z()),
            ))
            .child(info("База", "Z0 — чистый торец", "Зажим со стороны −Z")),
        Page::Paths => bar.child(cycles(s.cycle, cx)).when(!browser, |b| {
            b.child(info(
                "Проходы",
                format!(
                    "Торец {} · черн. {} · чист. {}",
                    job.plan.count(Cycle::Face),
                    job.plan.count(Cycle::Rough),
                    job.plan.count(Cycle::Finish)
                ),
                "Режимы — глубина и припуск",
            ))
        }),
        _ => return bar,
    };
    let toggle = button(
        "turn-browser",
        "Показать или скрыть браузер",
        browser,
        cx,
        |d, _, c| {
            if d.turn_active && !d.dialog && d.pending.is_none() {
                d.browser = !d.browser;
                c.notify();
            }
        },
    )
    .aria_toggled(browser.into());
    bar.child(group(
        "Вид",
        tiles().child(tile(toggle, Icon::Browser, "Браузер", 68., browser)),
    ))
}
