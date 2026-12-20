//! CamCraft profile ribbon: edits go through the current job, never through the post engine.
pub(in crate::ui) mod review;

use super::{Desktop, kit, workspace::button};
use crate::post::{Pair, Precision, Process, Profile};
use gpui::{prelude::*, *};
use kit::{SOFT, WARN, col, group, row, small, strong};
use review::Nudge;

pub(super) fn profile_bar(
    profile: Profile,
    process: Process,
    desktop: &Desktop,
    cx: &mut Context<Desktop>,
) -> Div {
    if let Err(reason) = profile.validate(process) {
        return row().child(strong(reason).text_color(rgb(kit::BAD))).child(
            button(
                "post-repair",
                "Восстановить профиль",
                false,
                cx,
                move |d, w, cx| d.change_profile(Profile::new(process), w, cx),
            )
            .child("Восстановить профиль"),
        );
    }

    let bar = row()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(12.))
        .child(group(
            "Профиль · сброс при смене",
            choices(profile, process, desktop, cx),
        ))
        .child(group("Смещение WCS", offsets(profile, cx)));
    if profile.pair == Pair::HncReview {
        return bar.child(review_controls(desktop, cx)).child(group(
            "Офлайн · без выдачи УП",
            two_rows()
                .child(strong("IRONMAC IMU-5X-400 PRO"))
                .child(small("Условная установка · не WCS"))
                .child(small("RTCP и УП не проверены").text_color(rgb(WARN))),
        ));
    }
    let (mode, limit) = profile.pair.limits();
    let (post, machine) = profile.pair.files();
    let status = two_rows()
        .child(strong(mode))
        .child(small(limit).text_color(rgb(WARN)));
    bar.child(group("Шаг координат", precision(profile, cx)))
        .child(group("Настройка", setting(profile, cx)))
        .child(group("Офлайн · без выдачи УП", status))
        .when(!desktop.compact, |bar| {
            bar.child(group(
                "Файлы профиля",
                two_rows().child(small(post)).child(small(machine)),
            ))
        })
}

fn two_rows() -> Div {
    col()
        .flex_shrink_0()
        .h(px(60.))
        .items_center()
        .justify_center()
        .gap(px(3.))
}

fn review_controls(desktop: &Desktop, cx: &mut Context<Desktop>) -> Div {
    if !desktop.hnc_loaded() {
        let reason = desktop
            .summary
            .as_ref()
            .and_then(|s| s.machine_error.as_deref());
        return group(
            "Обзор станка недоступен",
            two_rows()
                .child(
                    small(review::machine_problem(reason))
                        .text_color(rgb(WARN))
                        .max_w(px(390.))
                        .truncate(),
                )
                .child(strong("Запустите с --machine <папка с 6 STL>")),
        );
    }
    if !desktop.hnc_ready() {
        return group(
            "Изолированная сборка инструмента",
            two_rows()
                .child(strong("Нажмите HNC-848-D для обзора станка"))
                .child(small("B — вернуться к детали")),
        );
    }

    let reset = angle_button(desktop, Nudge::Zero, cx);

    let [a, c] = desktop.scene.review_ac;
    let mut angles = two_rows();
    for (axis, value, minus, plus) in [
        ("A", a, Nudge::AMinus, Nudge::APlus),
        ("C", c, Nudge::CMinus, Nudge::CPlus),
    ] {
        angles = angles.child(
            row()
                .id(("hnc-axis", minus as usize))
                .role(Role::Group)
                .aria_label(format!("Угол обзора {axis}: {value:.0}°"))
                .gap(px(3.))
                .child(strong(format!("{axis} {value:.0}°")).w(px(62.)))
                .child(angle_button(desktop, minus, cx))
                .child(angle_button(desktop, plus, cx)),
        );
    }
    let caption = if review::machine_view(desktop.scene.view) {
        "Углы обзора · не пределы осей"
    } else {
        "A/C: выберите станок или стол"
    };
    row()
        .child(group(
            "ЛКМ — орбита · колесо — зум",
            two_rows()
                .child(small("Виды под моделью · 6 / 5 / 1"))
                .child(reset),
        ))
        .child(group(caption, angles))
}

fn angle_button(desktop: &Desktop, step: Nudge, cx: &mut Context<Desktop>) -> Stateful<Div> {
    let (label, name) = match step {
        Nudge::AMinus => ("−15°", "Уменьшить A на 15°"),
        Nudge::APlus => ("+15°", "Увеличить A на 15°"),
        Nudge::CMinus => ("−30°", "Уменьшить C на 30°"),
        Nudge::CPlus => ("+30°", "Увеличить C на 30°"),
        Nudge::Zero => ("A/C → 0°", "Обнулить углы обзора A и C"),
    };
    let id = ("hnc-angle", step as usize);
    let cell = if step.next(&desktop.scene).is_some() {
        button(id, name, false, cx, move |d, w, cx| {
            w.focus(&d.focus, cx);
            d.nudge_review(step, cx);
        })
    } else {
        row()
            .id(id)
            .aria_label(format!("{name} · недоступно"))
            .justify_center()
            .h(px(26.))
            .opacity(0.45)
    };
    cell.px(px(3.))
        .w(px(if step == Nudge::Zero { 96. } else { 44. }))
        .child(label)
}

fn choices(
    profile: Profile,
    process: Process,
    desktop: &Desktop,
    cx: &mut Context<Desktop>,
) -> Div {
    let mut cells = row().gap(px(4.));
    let mut options = process.pairs();
    while let Some(pair) = options.next() {
        let mut column = two_rows().child(choice(profile, pair, desktop, cx));
        if let Some(other) = options.next() {
            column = column.child(choice(profile, other, desktop, cx));
        }
        cells = cells.child(column);
    }
    cells
}

// Selected values never reapply profile defaults.
fn selected(id: &'static str, label: &'static str, name: String) -> Div {
    row()
        .h(px(26.))
        .justify_center()
        .rounded(px(4.))
        .bg(rgb(kit::SELECTED))
        .text_color(rgb(SOFT))
        .child(div().id(id).aria_label(name).child(label))
}

fn choice(profile: Profile, pair: Pair, desktop: &Desktop, cx: &mut Context<Desktop>) -> Div {
    let (post, machine) = pair.files();
    let label = pair.label();
    let name = format!("{label} · {post} · {machine}");
    let width = px(if desktop.compact { 134. } else { 148. });
    if pair == profile.pair {
        if pair == Pair::HncReview && desktop.hnc_loaded() {
            return row().child(
                button(
                    "post-current",
                    format!("{label} · открыть обзор станка"),
                    true,
                    cx,
                    Desktop::reopen_review,
                )
                .aria_description("Сохранить углы стола и WCS. Для сброса углов — A/C → 0°")
                .w(width)
                .child(label),
            );
        }
        return selected("post-current", label, format!("Выбрано: {name}")).w(width);
    }
    row().child(
        button(
            ("post-pair", pair as usize),
            format!("Выбрать {name}"),
            false,
            cx,
            move |d, w, cx| d.change_profile(Profile::for_pair(pair), w, cx),
        )
        .w(width)
        .aria_description("Сбросить параметры поста до исходных значений")
        .child(label),
    )
}

fn offsets(profile: Profile, cx: &mut Context<Desktop>) -> Div {
    let value = row()
        .gap(px(3.))
        .child(step(profile, -1, cx))
        .child(
            row()
                .w(px(78.))
                .justify_center()
                .child(strong(profile.offset())),
        )
        .child(step(profile, 1, cx));
    let max = profile.pair.max_wcs();
    let mut more = row().gap(px(3.)).h(px(26.));
    if max <= 9 {
        more = more.child(small(format!("№ {} из {max}", profile.work_offset)));
    } else {
        for delta in [-100i16, -10, 10, 100] {
            more = more.child(step(profile, delta, cx));
        }
    }
    two_rows().child(value).child(more)
}

fn step(profile: Profile, delta: i16, cx: &mut Context<Desktop>) -> Stateful<Div> {
    let id = ("post-wcs", usize::from(delta.cast_unsigned()));
    let text = match delta {
        1 => "+".to_owned(),
        -1 => "−".to_owned(),
        _ => format!("{delta:+}"),
    };
    let cell = match profile.step(delta) {
        Some(next) => button(
            id,
            format!("Смещение WCS: {}", next.offset()),
            false,
            cx,
            move |d, w, cx| d.change_profile(next, w, cx),
        ),
        None => row()
            .id(id)
            .role(Role::Button)
            .aria_label(format!("WCS {delta:+} · недоступно"))
            .aria_description(format!("Диапазон профиля: 1…{}", profile.pair.max_wcs()))
            .opacity(0.45)
            .justify_center()
            .h(px(26.)),
    };
    cell.px(px(2.))
        .w(px(if delta.unsigned_abs() == 100 {
            37.
        } else {
            28.
        }))
        .child(text)
}

fn precision(profile: Profile, cx: &mut Context<Desktop>) -> Div {
    let mut fields = two_rows();
    for precision in [Precision::Metric, Precision::Inch] {
        let label = precision.label();
        let width = px(106.);
        fields = if precision == profile.precision {
            fields.child(
                selected(
                    "post-current-format",
                    label,
                    format!("Шаг координат: {label}"),
                )
                .w(width),
            )
        } else {
            fields.child(
                button(
                    ("post-format", precision as usize),
                    format!("Выбрать шаг координат {label}"),
                    false,
                    cx,
                    move |d, w, cx| {
                        d.change_profile(
                            Profile {
                                precision,
                                ..profile
                            },
                            w,
                            cx,
                        )
                    },
                )
                .aria_description("Единицы профиля, размеры модели остаются в миллиметрах")
                .w(width)
                .child(label),
            )
        };
    }
    fields
}

fn setting(profile: Profile, cx: &mut Context<Desktop>) -> Div {
    let (title, value) = profile.option();
    let fields = two_rows().child(small(title));
    let next = Profile {
        setting: profile.setting.next(),
        ..profile
    };
    fields.child(
        button(
            "post-setting",
            format!("{title}: {value}. Выбрать: {}", next.option().1),
            false,
            cx,
            move |d, w, cx| d.change_profile(next, w, cx),
        )
        .child(value)
        .child("›"),
    )
}
