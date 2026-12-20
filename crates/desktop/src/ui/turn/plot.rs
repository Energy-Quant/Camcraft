//! Diameter-labelled shaft section and nose-centre strokes using GPUI's public canvas API.
use super::*;
use crate::turn::{Plan, Xz};
use std::sync::Arc;

type Screen = Point<Pixels>;

pub(super) fn drawing(job: &Job) -> Stateful<Div> {
    let s = job.setup;
    let plan = Arc::clone(&job.plan);
    let drawing = canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                if let Err(error) = plot(bounds, s, &plan, window, cx) {
                    let p = bounds.origin + point(px(12.), px(8.));
                    label(p, error.into(), kit::BAD, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_full();

    div()
        .id("turn-section")
        .role(Role::Group)
        .aria_label(format!(
            "Разрез XZ. Центр вершины R{} мм. Сплошные линии — подача, пунктир — быстрые ходы. {}",
            s.nose_radius,
            job.summary()
        ))
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(drawing)
}

struct Frame {
    center: Screen,
    scale: f64,
    middle_z: f64,
}

impl Frame {
    fn fit(bounds: Bounds<Pixels>, start: f64, home: Xz) -> Result<Self, &'static str> {
        let w = f64::from(f32::from(bounds.size.width));
        let h = f64::from(f32::from(bounds.size.height));
        if w < 320. || h < 210. || !w.is_finite() || !h.is_finite() {
            return Err("Увеличьте область эскиза XZ");
        }
        let scale = ((w - 116.) / (home.z - start))
            .min((h - 156.) / home.x)
            .min(48.);
        Ok(Self {
            center: bounds.center() - point(px(0.), px(10.)),
            scale,
            middle_z: 0.5 * (start + home.z),
        })
    }

    // Equal physical scales. Only the X dimension labels use diameters.
    fn at(&self, x: f64, z: f64) -> Screen {
        self.center
            + point(
                px(((z - self.middle_z) * self.scale) as f32),
                px((-0.5 * x * self.scale) as f32),
            )
    }

    fn project(&self, p: Xz) -> Screen {
        self.at(p.x, p.z)
    }
}

fn plot(
    bounds: Bounds<Pixels>,
    s: Setup,
    plan: &Plan,
    w: &mut Window,
    cx: &mut App,
) -> Result<(), &'static str> {
    let f = Frame::fit(bounds, s.stock_start(), plan.home)?;
    let a = f.at(s.stock_diameter, s.stock_start());
    let b = f.at(-s.stock_diameter, s.face_stock);
    let jaw = f.at(0., s.jaw_z()).x;
    let stock = Bounds::new(a, size(b.x - a.x, b.y - a.y));
    w.paint_quad(fill(stock, rgb(kit::HEAD)));
    // The nominal section is not a claim about material left by any stroke.
    let mut contour = Vec::new();
    for pair in plan.profile.windows(2) {
        let [p, q] = pair else { continue };
        let x = p.x.min(q.x);
        let left = f.at(x, p.z);
        let right = f.at(-x, q.z);
        if right.x > left.x && right.y > left.y {
            w.paint_quad(fill(
                Bounds::new(left, size(right.x - left.x, right.y - left.y)),
                rgb(kit::RAISED),
            ));
        }
        for side in [-1., 1.] {
            contour.push([f.at(side * p.x, p.z), f.at(side * q.x, q.z)]);
        }
    }
    w.paint_quad(fill(
        Bounds::new(a, size(jaw - a.x, b.y - a.y)),
        rgb(kit::LINE),
    ));
    w.paint_quad(outline(stock, rgb(kit::MUTED), BorderStyle::Solid));
    lines(w, contour, kit::TEXT, 1.7, false)?;
    lines(
        w,
        [[point(jaw, a.y), point(jaw, b.y)]],
        kit::WARN,
        2.,
        false,
    )?;

    let z0 = f.at(0., 0.).x;
    let y0 = f.center.y;
    let home = f.project(plan.home);
    lines(
        w,
        [
            [point(a.x - px(12.), y0), point(home.x + px(18.), y0)],
            [point(z0, home.y - px(6.)), point(z0, b.y + px(9.))],
        ],
        kit::MUTED,
        0.8,
        false,
    )?;

    // Each stroke has its own lead and return in air. Never join the
    // end of one feed to the start of the next through the blank.
    let rapids = plan
        .rapid_lines()
        .map(|[a, b]| [f.project(a), f.project(b)]);
    lines(w, rapids, kit::SOFT, 1.3, true)?;
    for cycle in [Cycle::Face, Cycle::Rough, Cycle::Finish] {
        let feeds = plan
            .passes
            .iter()
            .filter(|p| p.cycle == cycle)
            .flat_map(|p| {
                let [a, b, c] = p.feed.map(|p| f.project(p));
                [[a, b], [b, c]]
            });
        let width = if cycle == Cycle::Finish { 2.4 } else { 1.7 };
        lines(w, feeds, ink(cycle), width, false)?;
    }

    label(
        point(a.x - px(43.), a.y - px(20.)),
        "+X (Ø)".into(),
        kit::SOFT,
        w,
        cx,
    );
    label(
        point(home.x + px(21.), y0 - px(8.)),
        "+Z".into(),
        kit::SOFT,
        w,
        cx,
    );
    label(
        point(z0 - px(7.), home.y - px(24.)),
        "Z0".into(),
        kit::SOFT,
        w,
        cx,
    );
    label(
        point(bounds.left() + px(12.), home.y - px(51.)),
        format!("Пруток  Ø{} × {} мм", s.stock_diameter, s.stock_length),
        kit::TEXT,
        w,
        cx,
    );
    label(
        point(bounds.right() - px(130.), home.y - px(51.)),
        format!("Центр R{} мм", s.nose_radius),
        kit::MUTED,
        w,
        cx,
    );
    label(
        point(a.x - px(10.), b.y + px(7.)),
        format!("Зажим {} мм", s.grip),
        kit::WARN,
        w,
        cx,
    );
    for (level, length, text) in [
        (
            35.,
            s.neck_length,
            format!("Шейка Ø{} · L {}", s.neck_diameter, s.neck_length),
        ),
        (
            64.,
            s.length,
            format!("Вал Ø{} · L {}", s.body_diameter, s.length),
        ),
    ] {
        let y = b.y + px(level);
        let start = f.at(0., -length).x;
        let tick = |x| [point(x, y - px(4.)), point(x, y + px(4.))];
        lines(
            w,
            [[point(start, y), point(z0, y)], tick(start), tick(z0)],
            kit::MUTED,
            1.,
            false,
        )?;
        let label_x = start.max(z0 - px(126.)).min(bounds.right() - px(145.));
        label(point(label_x, y + px(2.)), text, kit::SOFT, w, cx);
    }
    Ok(())
}

fn lines(
    w: &mut Window,
    segments: impl IntoIterator<Item = [Screen; 2]>,
    color: u32,
    width: f32,
    dashed: bool,
) -> Result<(), &'static str> {
    let mut path = PathBuilder::stroke(px(width));
    if dashed {
        path = path.dash_array(&[px(5.), px(4.)]);
    }
    let mut any = false;
    for [a, b] in segments {
        if a != b {
            path.move_to(a);
            path.line_to(b);
            any = true;
        }
    }
    if any {
        let path = path
            .build()
            .map_err(|_| "Ошибка: эскиз XZ показан не полностью")?;
        w.paint_path(path, rgb(color));
    }
    Ok(())
}

fn label(at: Screen, text: String, color: u32, w: &mut Window, cx: &mut App) {
    let run = TextRun {
        len: text.len(),
        font: w.text_style().font(),
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = w
        .text_system()
        .shape_line(text.into(), px(12.), &[run], None);
    if let Err(e) = line.paint(at, px(16.), TextAlign::Left, None, w, cx) {
        eprintln!("Ошибка подписи эскиза XZ: {e}");
    }
}
