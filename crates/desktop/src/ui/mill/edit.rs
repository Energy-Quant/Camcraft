//! Decimal input for the milling draft, based on GPUI keystrokes and CamCraft units.
use super::*;

const MAX_INPUT: usize = 18;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    Teeth,
    Speed,
    Chip,
    Axial,
    Radial,
    Plunge,
    Stickout,
}

impl Field {
    pub(super) fn info(self, c: Cut) -> (&'static str, f64, f64) {
        match self {
            Self::Teeth => ("Зубья", f64::from(c.teeth), 1.),
            Self::Speed => ("Vc, м/мин", c.vc, 5.),
            Self::Chip => ("fz, мм/зуб", c.fz, 0.005),
            Self::Axial => ("ap, мм", c.ap, 0.1),
            Self::Radial => ("ae, мм", c.ae, 0.1),
            Self::Plunge => ("Врезание, %", c.plunge_pct, 5.),
            Self::Stickout => ("Вылет, мм", c.stickout, 1.),
        }
    }

    fn set(self, mut c: Cut, value: f64) -> Result<Cut, String> {
        if !value.is_finite() || value <= 0. {
            return Err("Введите положительное конечное число.".into());
        }
        match self {
            Self::Teeth if value.fract() == 0. && value <= f64::from(u32::MAX) => {
                c.teeth = value as u32
            }
            Self::Teeth => return Err("Число зубьев должно быть целым.".into()),
            Self::Speed => c.vc = value,
            Self::Chip => c.fz = value,
            Self::Axial => c.ap = value,
            Self::Radial => c.ae = value,
            Self::Plunge => c.plunge_pct = value,
            Self::Stickout => c.stickout = value,
        }
        Ok(c)
    }

    pub(super) fn step(self, c: Cut, sign: f64) -> Result<Cut, String> {
        let (_, v, step) = self.info(c);
        self.set(c, ((v + step * sign) * 1e9).round() / 1e9)
    }
}

pub(super) struct Edit {
    pub(super) field: Field,
    pub(super) text: String,
    pub(super) replace: bool,
}

impl Edit {
    pub(super) fn new(field: Field, c: Cut) -> Self {
        Self {
            field,
            text: field.info(c).1.to_string(),
            replace: true,
        }
    }
    pub(super) fn commit(&self, c: Cut) -> Result<Cut, String> {
        if self.text.len() > MAX_INPUT {
            // A catalog or project value may have a longer round-trip representation.
            let original = self.field.info(c).1;
            if self.replace && self.text == original.to_string() {
                return self.field.set(c, original);
            }
            return Err(format!(
                "Слишком длинное число. Введите до {MAX_INPUT} знаков."
            ));
        }
        let number = self
            .text
            .parse::<f64>()
            .map_err(|_| "Проверьте число и десятичный разделитель.")?;
        self.field.set(c, number)
    }
    pub(super) fn type_key(&mut self, k: &Keystroke) {
        if k.modifiers.control || k.modifiers.platform {
            if matches!(k.key.as_str(), "a" | "ф") {
                self.replace = true;
            }
            return;
        }
        if k.key == "backspace" || k.key == "delete" {
            if self.replace || k.key == "delete" {
                self.text.clear();
            } else {
                self.text.pop();
            }
            self.replace = false;
            return;
        }
        let raw = k.key_char.as_deref().unwrap_or(&k.key);
        let token = match raw {
            "," | "." | "decimal" => ".",
            "-" | "−" => "-",
            s if s.len() == 1 && s.chars().all(|c| c.is_ascii_digit()) => s,
            _ => return,
        };
        if self.replace {
            self.text.clear();
            self.replace = false;
        }
        // Keep one overflow character so Enter rejects rather than truncates.
        if self.text.len() <= MAX_INPUT {
            self.text.push_str(token);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Cut, Edit, Field, MAX_INPUT, fields};

    #[test]
    fn accepting_a_long_project_value_does_not_round_it_to_the_ribbon_label() {
        let cut = Cut {
            fz: 0.012345678901234567,
            ..Cut::default()
        };
        let edit = Edit::new(Field::Chip, cut);
        assert!(edit.text.len() > MAX_INPUT);
        assert!(fields::number(cut.fz).starts_with('≈'));
        assert_eq!(edit.commit(cut).unwrap(), cut);
    }

    #[test]
    fn rejects_overflow_partial_and_invalid_entries_before_applying_a_cut() {
        let cut = Cut::default();
        let mut edit = Edit::new(Field::Teeth, cut);
        edit.replace = false;
        for text in [
            "",
            "-",
            "0",
            "1.5",
            "1..2",
            "NaN",
            "inf",
            "0000000000000000004",
        ] {
            edit.text = text.into();
            assert!(edit.commit(cut).is_err(), "{text}");
        }
        edit.text = "6".into();
        assert_eq!(edit.commit(cut).unwrap().teeth, 6);
    }
}
