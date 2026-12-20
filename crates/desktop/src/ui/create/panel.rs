//! Project chooser from CamCraft's own desktop kit and GPUI's accessible controls.
use super::{
    Axes, Control, Cursor, Desktop, FAMILIES, Family, MAX_NAME, SOURCES, Wizard, validate_name,
};
use crate::ui::{kit::*, workspace::button};
use gpui::{prelude::*, *};

impl Wizard {
    fn handle(&self, id: Control) -> Option<&FocusHandle> {
        self.focus.iter().find(|(c, _)| *c == id).map(|(_, h)| h)
    }

    pub(super) fn focused(&self, w: &Window) -> Option<Control> {
        self.focus
            .iter()
            .find(|(id, h)| h.is_focused(w) && self.form.available(*id))
            .map(|(id, _)| *id)
    }

    pub(super) fn focus(&mut self, id: Control, w: &mut Window, cx: &mut Context<Desktop>) {
        self.form.cursor = match id {
            Control::Name if self.form.cursor == Cursor::Idle => Cursor::All,
            Control::Name => Cursor::At(self.form.name().chars().count()),
            _ => Cursor::Idle,
        };
        if let Some(handle) = self.handle(id) {
            w.focus(handle, cx);
        }
        cx.notify();
    }

    pub(super) fn tab(&mut self, reverse: bool, w: &mut Window, cx: &mut Context<Desktop>) {
        let mut stops: Vec<_> = self
            .focus
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| self.form.available(*id))
            .collect();
        if reverse {
            stops.reverse();
        }
        let current = self.focused(w);
        let next = stops
            .iter()
            .skip_while(|&&id| Some(id) != current)
            .nth(1)
            .or(stops.first());
        if let Some(&id) = next {
            self.focus(id, w, cx);
        }
    }

    pub(super) fn panel(&self, cx: &mut Context<Desktop>) -> Div {
        let content = match self.form.family {
            Family::Mill => self.milling(cx),
            Family::Turn => sample(
                Icon::Stock,
                "Учебная заготовка · ступенчатый вал",
                "На эскизе X — диаметр. Размеры прутка и зажим — в «Заготовке».",
            ),
            Family::Laser => sample(
                Icon::Plane,
                "Пустой лист Photon",
                "В «Параметрах» задайте размеры фигуры, скорость и мощность.",
            ),
        };
        let title = row()
            .gap(px(9.))
            .child(sized_icon(Icon::New, 21.))
            .child(
                strong("Новый проект")
                    .text_size(px(17.))
                    .line_height(px(24.)),
            )
            .child(div().flex_1())
            .child(small(if self.form.cursor == Cursor::Idle {
                "1 / 2 / 3   Вид обработки   ·   Tab   Переход по полям"
            } else {
                "Ctrl+A   Выделить имя"
            }));
        let dialog = col()
            .id("project-wizard")
            .role(Role::Dialog)
            .aria_label("Новый проект")
            .aria_description("Выберите вид обработки и имя или откройте готовый проект.")
            .w_full()
            .max_w(px(600.))
            .max_h_full()
            .overflow_y_scroll()
            .rounded(px(9.))
            .border_1()
            .border_color(rgb(LINE))
            .bg(rgb(PANEL))
            .child(
                col()
                    .flex_shrink_0()
                    .p(px(16.))
                    .gap(px(12.))
                    .child(title)
                    .child(self.families(cx))
                    .child(self.first_step())
                    .child(content)
                    .child(self.name_field(cx)),
            )
            .child(rule())
            .child(self.footer(cx));
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(0x151922ab))
            .flex()
            .items_start()
            .justify_center()
            .pt(px(42.))
            .pb(px(10.))
            .px(px(10.))
            .child(dialog)
    }

    fn first_step(&self) -> Div {
        let hint = match self.form.family {
            Family::Mill => match self.form.axes {
                Axes::Three if self.form.import => "Выберите модель с плоским верхом.",
                Axes::Three => "«Учебная плита» выбрана. Для первого расчёта нажмите «Создать».",
                Axes::Four => "В «Стратегиях» сравните нормаль грани с осью Z детали.",
                Axes::Indexed => "В «Стратегиях» сравните наклон граней. Это не углы станка.",
                Axes::Five => "Изучите станок IRONMAC: «Постпроцессор» → «HNC-848-D · обзор».",
            },
            Family::Turn => "Нажмите «Создать» и измените Ø шейки кнопками − и + на «Главной».",
            Family::Laser => "Нажмите «Создать», затем в «Операциях» добавьте прямоугольник.",
        };
        row()
            .bg(rgb(HEAD))
            .rounded(px(5.))
            .gap(px(10.))
            .px(px(10.))
            .py(px(8.))
            .child(strong("Старт").text_color(rgb(SOFT)))
            .child(
                small(hint)
                    .id("new-first-step")
                    .role(Role::Status)
                    .flex_1()
                    .text_color(rgb(TEXT)),
            )
    }

    fn control(
        &self,
        id: impl Into<ElementId>,
        item: Control,
        title: &'static str,
        cx: &mut Context<Desktop>,
    ) -> Stateful<Div> {
        let active = self.form.selected(item);
        button(id, title, active, cx, move |d, w, c| {
            d.wizard_action(item, w, c)
        })
        .when_some(self.handle(item), |b, h| b.track_focus(h))
        .h(px(32.))
        .border_1()
        .border_color(rgb(if active { BLUE } else { LINE }))
        .focus(|s| s.border_color(rgb(SOFT)))
    }

    fn families(&self, cx: &mut Context<Desktop>) -> Stateful<Div> {
        let mut group = row()
            .id("new-process")
            .role(Role::Group)
            .aria_label("Вид обработки")
            .gap(px(8.));
        for (family, digit, label) in FAMILIES {
            let glyph = match family {
                Family::Mill => Icon::Tool,
                Family::Turn => Icon::Turn,
                Family::Laser => Icon::Laser,
            };
            let item = Control::Family(family);
            let active = self.form.selected(item);
            group = group.child(
                self.control(("new-family", family as usize), item, label, cx)
                    .aria_toggled(active.into())
                    .aria_keyshortcuts(digit)
                    .relative()
                    .flex_1()
                    .flex_col()
                    .h(px(78.))
                    .gap(px(6.))
                    .rounded(px(6.))
                    .when(!active, |b| b.bg(rgb(HEAD)))
                    .child(small(digit).absolute().top(px(5.)).right(px(8.)))
                    .child(sized_icon(glyph, 32.))
                    .child(strong(label)),
            );
        }
        group
    }

    fn milling(&self, cx: &mut Context<Desktop>) -> Div {
        let mut axes = row()
            .id("new-axes")
            .role(Role::TabList)
            .aria_label("Оси фрезерования")
            .flex_1()
            .gap(px(4.));
        for axis in Axes::ALL {
            axes = axes.child(
                self.control(
                    ("new-axis", axis as usize),
                    Control::Axes(axis),
                    axis.label(),
                    cx,
                )
                .role(Role::Tab)
                .aria_selected(axis == self.form.axes)
                .aria_description(scope(axis))
                .flex_1()
                .child(axis.label()),
            );
        }
        let mut sources = row()
            .id("new-model")
            .role(Role::Group)
            .aria_label("Источник модели")
            .flex_1()
            .gap(px(6.));
        for (import, label) in SOURCES {
            let glyph = if import { Icon::Open } else { Icon::Stock };
            sources = sources.child(
                self.control(
                    ("new-source", usize::from(import)),
                    Control::Import(import),
                    label,
                    cx,
                )
                .aria_toggled((self.form.import == import).into())
                .flex_1()
                .gap(px(6.))
                .child(icon(glyph))
                .child(label),
            );
        }
        let tint = if self.form.axes == Axes::Three {
            OK
        } else {
            WARN
        };
        let hint = if self.form.import {
            "После «Создать» выберите файл STL, STEP, OBJ или .camproj."
        } else {
            "Файл не нужен. Верхняя плоская грань уже выбрана."
        };
        col()
            .gap(px(10.))
            .child(setting("Оси", axes, scope(self.form.axes), tint))
            .child(setting("Модель", sources, hint, MUTED))
    }

    fn name_field(&self, cx: &mut Context<Desktop>) -> Div {
        let name = self.form.name();
        let error = validate_name(&name).err();
        let label = row()
            .gap(px(10.))
            .child(strong("Имя проекта"))
            .when_some(error, |r, reason| {
                r.child(
                    small(reason)
                        .id("new-name-error")
                        .role(Role::Status)
                        .text_color(rgb(BAD)),
                )
            })
            .child(div().flex_1())
            .child(small(format!("{} / {MAX_NAME}", name.chars().count())));
        let activate = cx.listener(|d, _: &(), w, c| d.wizard_action(Control::Name, w, c));
        let field = row()
            .id("new-project-name")
            .role(Role::TextInput)
            .aria_label(format!("Имя проекта: {name}"))
            .aria_description(error.unwrap_or("Обязательное поле. Ctrl+A выделяет имя целиком."))
            .aria_keyshortcuts("Control+A")
            .tab_index(0)
            .when_some(self.handle(Control::Name), |b, h| b.track_focus(h))
            .cursor_pointer()
            .bg(rgb(INPUT))
            .rounded(px(4.))
            .border_1()
            .border_color(rgb(if error.is_some() { BAD } else { LINE }))
            .when(error.is_none(), |b| b.focus(|s| s.border_color(rgb(BLUE))))
            .h(px(35.))
            .px(px(10.))
            .whitespace_nowrap()
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|d, _, w, c| {
                    c.stop_propagation();
                    d.wizard_action(Control::Name, w, c);
                }),
            )
            .on_a11y_action(AccessibleAction::Click, move |_, w, c| activate(&(), w, c));
        let field = match self.form.cursor {
            Cursor::Idle => field.child(div().min_w_0().truncate().child(name)),
            Cursor::All => field.child(div().bg(rgb(PRIMARY)).child(name)),
            Cursor::At(at) => field
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .child(name.chars().take(at).collect::<String>()),
                )
                .child(div().w(px(1.)).h(px(17.)).flex_shrink_0().bg(rgb(SOFT)))
                .child(name.chars().skip(at).collect::<String>()),
        };
        col().gap(px(5.)).child(label).child(field)
    }

    fn footer(&self, cx: &mut Context<Desktop>) -> Div {
        let open = self
            .control("new-open", Control::Open, "Открыть проект…", cx)
            .gap(px(7.))
            .child(icon(Icon::Open))
            .child("Открыть проект…")
            .when(self.form.cursor == Cursor::Idle, |b| {
                b.aria_keyshortcuts("Control+O").child(small("Ctrl+O"))
            });
        let cancel = self
            .control("new-cancel", Control::Cancel, "Отмена", cx)
            .aria_keyshortcuts("Escape")
            .px(px(12.))
            .gap(px(8.))
            .child("Отмена")
            .child(small("Esc"));
        let create = match validate_name(&self.form.name()) {
            Ok(_) => self
                .control("new-confirm", Control::Create, "Создать", cx)
                .aria_keyshortcuts("Enter")
                .bg(rgb(PRIMARY))
                .border_color(rgb(BLUE)),
            Err(reason) => row()
                .id("new-confirm")
                .role(Role::Button)
                .aria_label("Создать · недоступно")
                .aria_description(reason)
                .h(px(32.))
                .rounded(px(4.))
                .bg(rgb(RAISED))
                .opacity(0.52),
        };
        row()
            .flex_shrink_0()
            .bg(rgb(HEAD))
            .px(px(18.))
            .py(px(12.))
            .gap(px(9.))
            .child(open)
            .child(div().flex_1())
            .child(cancel)
            .child(
                create
                    .px(px(14.))
                    .gap(px(9.))
                    .child(strong("Создать"))
                    .child(small("Enter").text_color(rgb(TEXT))),
            )
    }
}

fn scope(axes: Axes) -> &'static str {
    match axes {
        Axes::Three => "Черновые проходы по верхней плоской грани.",
        Axes::Four => "Только анализ. Нет развёртки и расчёта подачи с поворотом.",
        Axes::Indexed => "Только анализ. Нет расчёта индексации и отвода.",
        Axes::Five => "Обзор станка, не расчёт 5 осей. Без выдачи УП.",
    }
}

fn setting(label: &'static str, options: Stateful<Div>, note: &'static str, tint: u32) -> Div {
    col()
        .gap(px(4.))
        .child(row().child(strong(label).w(px(84.))).child(options))
        .child(
            small(note)
                .id(label)
                .role(Role::Status)
                .ml(px(84.))
                .text_color(rgb(tint)),
        )
}

fn sample(glyph: Icon, title: &'static str, detail: &'static str) -> Div {
    row()
        .rounded(px(5.))
        .bg(rgb(HEAD))
        .p(px(12.))
        .gap(px(12.))
        .child(sized_icon(glyph, 25.))
        .child(col().gap(px(3.)).child(strong(title)).child(small(detail)))
}
