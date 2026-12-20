//! Single-process project requests from the CamCraft Ribbon brief and GPUI's focus API.
mod panel;

use super::Desktop;
use crate::post::Axes;
use gpui::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Mill { axes: Axes, import: bool },
    Turn,
    Laser,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Request {
    pub(super) name: String,
    pub(super) kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Family {
    Mill,
    Turn,
    Laser,
}

const FAMILIES: [(Family, &str, &str); 3] = [
    (Family::Mill, "1", "Фрезерование"),
    (Family::Turn, "2", "Точение"),
    (Family::Laser, "3", "Лазер · Photon"),
];
const SOURCES: [(bool, &str); 2] = [(false, "Учебная плита"), (true, "Импорт модели")];
const MAX_NAME: usize = 48;

fn validate_name(value: &str) -> Result<&str, &'static str> {
    if value.chars().count() > MAX_NAME {
        return Err("Сократите имя проекта");
    }
    if value.chars().any(char::is_control) || value.contains(['\u{2028}', '\u{2029}']) {
        return Err("Имя должно быть в одну строку");
    }
    if value.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("Нельзя использовать / \\ : * ? \" < > |");
    }
    let name = value.trim();
    if name.is_empty() {
        return Err("Введите имя проекта");
    }
    if name.ends_with('.') {
        return Err("Уберите точку в конце имени");
    }
    Ok(name)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Control {
    Family(Family),
    Axes(Axes),
    Import(bool),
    Name,
    Open,
    Cancel,
    Create,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cursor {
    Idle,
    All,
    At(usize), // Unicode scalar offset, never a byte offset.
}

struct Form {
    family: Family,
    axes: Axes,
    import: bool,
    custom_name: Option<String>,
    cursor: Cursor,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            family: Family::Mill,
            axes: Axes::Three,
            import: false,
            custom_name: None,
            cursor: Cursor::Idle,
        }
    }
}

impl Form {
    fn name(&self) -> String {
        self.custom_name
            .clone()
            .unwrap_or_else(|| match self.family {
                Family::Mill => {
                    let part = if self.import {
                        "Деталь"
                    } else {
                        "Учебная плита"
                    };
                    format!("{part} · {}", self.axes.label())
                }
                Family::Turn => "Ступенчатый вал".into(),
                Family::Laser => "Лист Photon".into(),
            })
    }

    fn request(&self) -> Result<Request, &'static str> {
        let kind = match self.family {
            Family::Mill => Kind::Mill {
                axes: self.axes,
                import: self.import,
            },
            Family::Turn => Kind::Turn,
            Family::Laser => Kind::Laser,
        };
        Ok(Request {
            name: validate_name(&self.name())?.to_owned(),
            kind,
        })
    }

    fn selected(&self, control: Control) -> bool {
        match control {
            Control::Family(family) => self.family == family,
            Control::Axes(axes) => self.axes == axes,
            Control::Import(import) => self.import == import,
            _ => false,
        }
    }

    fn available(&self, control: Control) -> bool {
        match control {
            Control::Axes(_) | Control::Import(_) => self.family == Family::Mill,
            Control::Create => validate_name(&self.name()).is_ok(),
            _ => true,
        }
    }

    fn select(&mut self, control: Control) {
        match control {
            Control::Family(family) => self.family = family,
            Control::Axes(axes) => self.axes = axes,
            Control::Import(import) => self.import = import,
            _ => {}
        }
    }

    fn edit(&mut self, key: &str, text: Option<&str>) {
        let name = self.name();
        let len = name.chars().count();
        let all = self.cursor == Cursor::All;
        let at = match self.cursor {
            Cursor::At(pos) => pos.min(len),
            _ => len,
        };
        match key {
            "home" => self.cursor = Cursor::At(0),
            "end" => self.cursor = Cursor::At(len),
            "left" => self.cursor = Cursor::At(if all { 0 } else { at.saturating_sub(1) }),
            "right" => self.cursor = Cursor::At((at + 1).min(len)),
            _ => {
                let (mut before, mut after) = if all {
                    (String::new(), String::new())
                } else {
                    (
                        name.chars().take(at).collect(),
                        name.chars().skip(at).collect(),
                    )
                };
                match key {
                    "backspace" => {
                        before.pop();
                    }
                    "delete" => after = after.chars().skip(1).collect(),
                    _ => {
                        let s = if key == "space" {
                            " "
                        } else {
                            text.unwrap_or(key)
                        };
                        let mut chars = s.chars();
                        let (Some(c), None) = (chars.next(), chars.next()) else {
                            return;
                        };
                        // Keep a single excess character, so Enter cannot accept a truncated name.
                        if c.is_control()
                            || matches!(c, '\u{2028}' | '\u{2029}')
                            || (!all && len > MAX_NAME)
                        {
                            return;
                        }
                        before.push(c);
                    }
                }
                self.cursor = Cursor::At(before.chars().count());
                before.push_str(&after);
                self.custom_name = Some(before);
            }
        }
    }
}

pub(super) struct Wizard {
    form: Form,
    focus: Vec<(Control, FocusHandle)>,
}

impl Wizard {
    fn new(cx: &mut Context<Desktop>) -> Self {
        let focus = FAMILIES
            .into_iter()
            .map(|(family, _, _)| Control::Family(family))
            .chain(Axes::ALL.map(Control::Axes))
            .chain(SOURCES.map(|(import, _)| Control::Import(import)))
            .chain([Control::Name, Control::Open])
            .chain([Control::Cancel, Control::Create])
            .map(|id| (id, cx.focus_handle()))
            .collect();
        Self {
            form: Form::default(),
            focus,
        }
    }
}

impl Desktop {
    pub(super) fn open_new(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog || self.pending.is_some() || self.wizard.is_some() {
            return;
        }
        if self.file_busy(cx) || !self.can_navigate(cx) {
            self.navigation_refused(cx);
            return;
        }
        self.drag = None;
        self.click_start = None;
        let mut wizard = Wizard::new(cx);
        wizard.focus(Control::Family(Family::Mill), w, cx);
        self.wizard = Some(wizard);
    }

    fn wizard_action(&mut self, id: Control, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog || self.pending.is_some() {
            return;
        }
        let Some(wizard) = self.wizard.as_mut() else {
            return;
        };
        match id {
            Control::Cancel | Control::Open => {
                self.wizard = None;
                self.restore_workspace_focus(w, cx);
                if id == Control::Open {
                    self.choose(false, w, cx);
                }
                cx.notify();
            }
            Control::Create => {
                let Ok(request) = wizard.form.request() else {
                    wizard.focus(Control::Name, w, cx);
                    return;
                };
                self.wizard = None;
                self.create_project(request, w, cx);
            }
            _ if wizard.form.available(id) => {
                wizard.form.select(id);
                wizard.focus(id, w, cx);
            }
            _ => {}
        }
    }

    pub(super) fn wizard_key(&mut self, ev: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(wizard) = self.wizard.as_mut() else {
            return;
        };
        let k = &ev.keystroke;
        let key = k.key.as_str();
        let m = k.modifiers;
        let focused = wizard.focused(w);
        let editing = focused == Some(Control::Name);
        // Only a visible wizard button may receive GPUI's native key-up click.
        // On the already selected option Enter accepts the project instead.
        if !ev.is_held
            && !m.modified()
            && focused.is_some_and(|id| {
                id != Control::Name
                    && (matches!(key, "space" | " ")
                        || (key == "enter" && !wizard.form.selected(id)))
            })
        {
            return;
        }
        cx.stop_propagation();
        if m.alt {
            return;
        }
        if m.control || m.platform {
            if editing && matches!(key, "a" | "A" | "ф" | "Ф") {
                wizard.form.cursor = Cursor::All;
                cx.notify();
            } else if !editing && !ev.is_held && !m.shift && matches!(key, "o" | "щ") {
                self.wizard_action(Control::Open, w, cx);
            }
            return;
        }
        match key {
            "tab" => wizard.tab(m.shift, w, cx),
            "escape" if !ev.is_held => self.wizard_action(Control::Cancel, w, cx),
            "enter" if !ev.is_held && !m.shift => self.wizard_action(Control::Create, w, cx),
            "enter" | "escape" => {}
            _ if editing => {
                wizard.form.edit(key, k.key_char.as_deref());
                cx.notify();
            }
            _ if !ev.is_held && !m.shift => {
                if let Some((family, _, _)) =
                    FAMILIES.into_iter().find(|(_, digit, _)| *digit == key)
                {
                    self.wizard_action(Control::Family(family), w, cx);
                }
            }
            _ => {}
        }
    }

    pub(super) fn wizard_panel(&self, cx: &mut Context<Self>) -> Div {
        self.wizard
            .as_ref()
            .map_or_else(div, |wizard| wizard.panel(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::{Axes, Control, Cursor, Family, Form, Kind, MAX_NAME, SOURCES, validate_name};

    #[test]
    fn name_is_one_bounded_unicode_component() {
        for bad in [
            "", "  ", ".", "..", "a/b", "a\\b", "x:y", "x?", "A\nB", "A\0",
        ] {
            assert!(validate_name(bad).is_err(), "{bad:?}");
        }
        assert_eq!(validate_name("  Вал ABC 2  "), Ok("Вал ABC 2"));
        assert!(validate_name(&"Я".repeat(MAX_NAME)).is_ok());
        assert!(validate_name(&"Я".repeat(MAX_NAME + 1)).is_err());
    }

    #[test]
    fn one_family_per_request_and_only_milling_carries_the_source() {
        let mut form = Form::default();
        assert_eq!((form.axes, form.import), (Axes::Three, false));
        assert!(form.name().starts_with("Учебная плита"));
        for axes in Axes::ALL {
            form.select(Control::Axes(axes));
            for (import, _) in SOURCES {
                form.select(Control::Import(import));
                let request = form.request().unwrap();
                assert_eq!(request.kind, Kind::Mill { axes, import });
                assert!(request.name.contains(axes.label()));
                assert_eq!(request.name.starts_with("Деталь"), import);
            }
        }
        form.select(Control::Import(false));
        let plate = form.request().unwrap();
        for (family, kind) in [(Family::Turn, Kind::Turn), (Family::Laser, Kind::Laser)] {
            form.select(Control::Family(family));
            assert!(!form.available(Control::Import(true)));
            assert_eq!(form.request().unwrap().kind, kind);
            assert_ne!(form.name(), plate.name);
        }
        form.select(Control::Family(Family::Mill));
        assert_eq!(form.request().unwrap(), plate);
    }

    #[test]
    fn editing_replaces_the_suggestion_and_keeps_digits_in_the_name() {
        let mut form = Form {
            cursor: Cursor::All,
            ..Form::default()
        };
        form.edit("backspace", None);
        assert!(!form.available(Control::Create));
        assert!(form.available(Control::Open));
        form.edit("d", Some("В"));
        form.edit("space", None);
        form.edit("2", None);
        form.edit("left", None);
        form.edit("backspace", None);
        form.select(Control::Family(Family::Laser));
        assert_eq!(form.request().unwrap().name, "В2");
    }
}
