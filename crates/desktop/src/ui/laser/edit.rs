//! Numeric drafts for the Photon document and the selected operation, in native units.
use super::*;
use photon_cam::{Object, Shape};

// Keep round-trip precision without expanding an imported exponent to hundreds of zeros.
pub(super) fn exact(value: f64) -> String {
    let text = value.to_string();
    if text.len() > 18 {
        format!("{value:e}")
    } else {
        text
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    Speed,
    Power,
    Passes,
    Spacing,
    Angle,
    X,
    Y,
    Width,
    Height,
    Diameter,
    BedX,
    BedY,
    SMax,
}

impl Field {
    pub(super) fn page(self) -> Page {
        match self {
            Self::BedX | Self::BedY | Self::SMax => Page::Post,
            _ => Page::Cut,
        }
    }

    pub(super) fn details(self) -> (&'static str, &'static str) {
        match self {
            Self::Speed => ("speed", "Скорость, мм/с"),
            Self::Power => ("power", "Мощность, %"),
            Self::Passes => ("passes", "Проходы"),
            Self::Spacing => ("spacing", "Шаг, мм"),
            Self::Angle => ("angle", "Угол, °"),
            Self::X => ("x", "X, мм"),
            Self::Y => ("y", "Y, мм"),
            Self::Width => ("width", "Ширина, мм"),
            Self::Height => ("height", "Высота, мм"),
            Self::Diameter => ("diameter", "Диаметр, мм"),
            Self::BedX => ("bed-x", "Стол X, мм"),
            Self::BedY => ("bed-y", "Стол Y, мм"),
            Self::SMax => ("s-max", "$30 · S max"),
        }
    }

    // Display only. The draft always starts from the round-trip value below.
    pub(super) fn display(value: f64) -> String {
        let exact = value.to_string();
        if exact.len() <= 9 {
            return exact;
        }
        let rounded = format!("{value:.5}");
        let short = rounded.trim_end_matches('0').trim_end_matches('.');
        if short.len() <= 8 && short != "0" && short != "-0" {
            format!("≈{short}")
        } else {
            format!("≈{value:.2e}")
        }
    }

    fn primitive(job: &Job) -> Result<&Object, String> {
        job.operation()
            .and_then(|op| job.doc().object(op.object_id))
            .filter(|o| matches!(o.shape, Shape::Rect | Shape::Ellipse))
            .ok_or_else(|| "Выберите примитив".into())
    }

    pub(super) fn value(self, job: &Job) -> Result<f64, String> {
        let op = || job.operation().ok_or("Выберите операцию");
        Ok(match self {
            Self::Speed => op()?.speed_mm_s,
            Self::Power => op()?.power_pct,
            Self::Passes => f64::from(op()?.passes),
            Self::Spacing if matches!(op()?.mode, Mode::Raster | Mode::Fill) => op()?.spacing_mm,
            Self::Angle if op()?.mode == Mode::Fill => op()?.angle_deg,
            Self::Spacing => return Err("Шаг доступен для штриховки и растра.".into()),
            Self::Angle => return Err("Угол доступен для штриховки.".into()),
            Self::X => Self::primitive(job)?.origin[0],
            Self::Y => Self::primitive(job)?.origin[1],
            Self::Width | Self::Diameter => Self::primitive(job)?.size[0],
            Self::Height => Self::primitive(job)?.size[1],
            Self::BedX => job.doc().bed_mm[0],
            Self::BedY => job.doc().bed_mm[1],
            Self::SMax if job.target == Target::Grbl => f64::from(job.doc().s_max),
            Self::SMax => return Err("Шкала $30 применяется только для GRBL.".into()),
        })
    }

    fn change(self, job: &Job, value: f64) -> Result<Change, String> {
        if !value.is_finite() {
            return Err("Введите конечное число".into());
        }
        Ok(match self {
            Self::Speed => Change::Speed(value),
            Self::Power => Change::Power(value),
            Self::Passes if value.fract() == 0. && (1.0..=100.0).contains(&value) => {
                Change::Passes(value as u16)
            }
            Self::Passes => return Err("Число проходов должно быть целым от 1 до 100".into()),
            Self::Spacing => Change::Spacing(value),
            Self::Angle => Change::Angle(value),
            Self::BedX => Change::Bed([value, job.doc().bed_mm[1]]),
            Self::BedY => Change::Bed([job.doc().bed_mm[0], value]),
            Self::SMax if value.fract() == 0. && (1.0..=f64::from(u32::MAX)).contains(&value) => {
                Change::SMax(value as u32)
            }
            Self::SMax => return Err("Для $30 нужно целое число от 1 до 4 294 967 295".into()),
            field => {
                let obj = Self::primitive(job)?;
                let (mut origin, mut size) = (obj.origin, obj.size);
                match field {
                    Self::X => origin[0] = value,
                    Self::Y => origin[1] = value,
                    Self::Width => size[0] = value,
                    Self::Height => size[1] = value,
                    Self::Diameter => size = [value; 2],
                    _ => return Err("Недоступный размер объекта".into()),
                }
                Change::Bounds { origin, size }
            }
        })
    }

    pub(super) fn step(self, job: &Job, sign: f64) -> Result<Change, String> {
        let amount = match self {
            Self::Spacing => 0.01,
            Self::Angle => 5.,
            Self::BedX | Self::BedY => 10.,
            Self::SMax => 100.,
            _ => 1.,
        };
        let value = self.value(job)? + sign * amount;
        // Suppress binary tails from repeated nudges without rounding imported precision.
        let rounded = (value * 1e9).round() / 1e9;
        self.change(
            job,
            if (value - rounded).abs() < 1e-13 {
                rounded
            } else {
                value
            },
        )
    }
}

pub(super) struct Edit {
    pub field: Field,
    pub text: String,
    replace: bool,
}

impl Edit {
    pub(super) fn new(field: Field, job: &Job) -> Result<Self, String> {
        Ok(Self {
            field,
            text: exact(field.value(job)?),
            replace: true,
        })
    }

    pub(super) fn action(&self, job: &Job) -> Result<Change, String> {
        if !self.replace && self.text.len() > 18 {
            return Err("Введите не более 18 символов".into());
        }
        let value = match self.field {
            Field::Passes | Field::SMax => f64::from(
                self.text
                    .parse::<u32>()
                    .map_err(|_| "Введите целое положительное число")?,
            ),
            _ => self.text.parse().map_err(|_| "Проверьте введённое число")?,
        };
        self.field.change(job, value)
    }

    fn input(&mut self, key: &str) -> bool {
        let ch = match key {
            "backspace" | "delete" => {
                if self.replace || key == "delete" {
                    self.text.clear();
                } else {
                    self.text.pop();
                }
                self.replace = false;
                return true;
            }
            "," | "." => '.',
            "-" => '-',
            _ if key.len() == 1 && key.as_bytes().first().is_some_and(u8::is_ascii_digit) => {
                key.chars().next().unwrap_or_default()
            }
            _ => return false,
        };
        if self.replace {
            self.text.clear();
            self.replace = false;
        }
        if self.text.len() <= 18 {
            self.text.push(ch);
        }
        true
    }
}

impl LaserPane {
    fn adjacent(&self, forward: bool) -> Option<Cmd> {
        let job = self.job.as_ref()?;
        let ops = &job.doc().operations;
        let pos = ops.iter().position(|op| Some(op.id) == job.selected);
        let op = if forward {
            pos.and_then(|i| ops.get(i + 1)).or_else(|| ops.first())
        } else {
            pos.and_then(|i| i.checked_sub(1))
                .and_then(|i| ops.get(i))
                .or_else(|| ops.last())
        }?;
        Some(Cmd::Apply(Change::Select(op.id)))
    }

    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.to_lowercase();
        let key = key.as_str();
        let mods = event.keystroke.modifiers;
        if self.pending.is_some() {
            match key {
                "escape" => self.act(Cmd::Cancel, window, cx),
                "tab" => {
                    let focus = if self.keep.is_focused(window) {
                        &self.discard
                    } else {
                        &self.keep
                    };
                    window.focus(focus, cx);
                }
                "enter" | "space"
                    if self.keep.is_focused(window) || self.discard.is_focused(window) =>
                {
                    return;
                }
                _ => {}
            }
            cx.stop_propagation();
            return;
        }
        if !self.focus.is_focused(window) && self.can_edit() {
            match key {
                "enter" | "space" => return,
                "escape" => {
                    self.activate(window, cx);
                    cx.stop_propagation();
                    return;
                }
                "tab" if !mods.control && !mods.platform && !mods.alt => {
                    if mods.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }
        if matches!(key, "f8" | "f9" | "f10") || mods.alt || self.busy.is_some() {
            return;
        }
        let cmd = if key == "f1" && !event.is_held {
            Some(Cmd::Help)
        } else if let Some(edit) = &mut self.edit {
            let input = match key {
                "backspace" | "delete" => key,
                _ => event.keystroke.key_char.as_deref().unwrap_or(key),
            };
            match key {
                "escape" => Some(Cmd::Cancel),
                "enter" => Some(Cmd::Commit),
                _ if !mods.control && !mods.platform && edit.input(input) => {
                    self.notice = (edit.text.len() > 18)
                        .then(|| ("Введите не более 18 символов".into(), BAD));
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                _ => None,
            }
        } else if mods.control || mods.platform {
            match key {
                "z" | "я" if !mods.shift => Some(Cmd::Apply(Change::Undo)),
                "y" | "н" | "z" | "я" => Some(Cmd::Apply(Change::Redo)),
                "o" | "щ" => Some(Cmd::Open),
                "s" | "ы" if self.job.is_some() => Some(Cmd::Save),
                _ => None,
            }
        } else {
            match key {
                "up" if mods.shift && self.selected().is_some() => {
                    Some(Cmd::Apply(Change::Move(-1)))
                }
                "down" if mods.shift && self.selected().is_some() => {
                    Some(Cmd::Apply(Change::Move(1)))
                }
                "b" | "и" if !event.is_held && self.job.is_some() => Some(Cmd::Browser),
                "i" | "ш" if !event.is_held && self.job.is_some() => Some(Cmd::Page(Page::Cut)),
                "up" | "[" | "х" => self.adjacent(false),
                "down" | "]" | "ъ" => self.adjacent(true),
                "tab" => self.adjacent(!mods.shift),
                "space" | " " if !event.is_held => self.selected().map(|op| Cmd::Toggle(op.id)),
                "1" => Some(Cmd::Apply(Change::Mode(Mode::Engrave))),
                "2" => Some(Cmd::Apply(Change::Mode(Mode::Cut))),
                "3" => Some(Cmd::Apply(Change::Mode(Mode::Fill))),
                "4" | "5" | "6" | "7" | "8" if !event.is_held => {
                    let field = match key {
                        "4" => Field::Speed,
                        "5" => Field::Power,
                        "6" => Field::Passes,
                        "7" => Field::Spacing,
                        _ => Field::Angle,
                    };
                    Some(Cmd::Edit(field))
                }
                "g" | "п" => Some(Cmd::Apply(Change::Target(Target::Grbl))),
                "r" | "к" => Some(Cmd::Apply(Change::Target(Target::Ruida))),
                "+" | "=" => Some(Cmd::Step(Field::Speed, 1.)),
                "-" => Some(Cmd::Step(Field::Speed, -1.)),
                "f" | "а" => Some(Cmd::Fit),
                "t" | "е" if !event.is_held => Some(Cmd::Travels),
                "?" if !event.is_held => Some(Cmd::Help),
                "escape" if self.help => Some(Cmd::Help),
                _ => None,
            }
        };
        if let Some(cmd) = cmd {
            self.act(cmd, window, cx);
            cx.stop_propagation();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Change, Edit, Field, Job, Page, Primitive};

    #[test]
    fn post_and_geometry_drafts_validate_before_commit() {
        let mut job = Job::blank("Метка".into()).unwrap();
        assert_eq!(Field::SMax.page(), Page::Post);
        assert_eq!(Field::Power.page(), Page::Cut);
        assert!(Edit::new(Field::Speed, &job).is_err());
        let mut scale = Edit::new(Field::SMax, &job).unwrap();
        for key in ["5", ",", "5"] {
            assert!(scale.input(key));
        }
        assert!(scale.action(&job).is_err());
        assert!(Field::SMax.change(&job, f64::NAN).is_err());
        assert!(Field::SMax.change(&job, 4_294_967_296.).is_err());
        job.apply(Change::Add(Primitive::Circle)).unwrap();
        let mut edit = Edit::new(Field::Diameter, &job).unwrap();
        for key in ["1", "2", ",", "5"] {
            assert!(edit.input(key));
        }
        job.apply(edit.action(&job).unwrap()).unwrap();
        assert_eq!(job.doc().objects[0].size, [12.5; 2]);
        let before = job.doc().clone();
        let length = job.length_mm;
        for (field, invalid) in [(Field::Diameter, 0.), (Field::X, 300.), (Field::BedX, 1.)] {
            assert!(job.apply(field.change(&job, invalid).unwrap()).is_err());
            assert_eq!(job.doc(), &before);
            assert_eq!(job.length_mm, length);
        }
        job.apply(Change::Undo).unwrap();
        assert_ne!(job.doc().objects[0].size, [12.5; 2]);
        job.apply(Change::Redo).unwrap();
        assert_eq!(job.doc(), &before);
    }
}
