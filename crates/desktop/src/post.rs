//! Local profile preferences from CamCraft's own post manifests and machine examples.
//! This module neither loads a script nor approves a toolpath, machine or controller.
mod catalog;

pub(crate) use catalog::Pair;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Axes {
    Three,
    Four,
    Indexed,
    Five,
}

impl Axes {
    pub const ALL: [Self; 4] = [Self::Three, Self::Four, Self::Indexed, Self::Five];

    pub fn label(self) -> &'static str {
        match self {
            Self::Three => "3 оси",
            Self::Four => "4 оси",
            Self::Indexed => "3+2",
            Self::Five => "5 осей",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Process {
    Mill(Axes),
    Turn,
}

// Linear word resolution is fixed by the dialect's format, not a free
// decimal count. Neither format changes the model's millimetre coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Precision {
    Metric,
    Inch,
}

impl Precision {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Metric => "0,001 мм",
            Self::Inch => "0,0001 дюйма",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Rollover {
    Machine,
    Wrap360,
    Unwrapped,
}

// The machine/post pair determines the available option; there are no
// spindle or RTCP switches which could claim an unverified capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Setting {
    Mill { optional_stop: bool },
    Mach4 { rollover: Rollover },
    Turn { thread_cycle: bool },
    Review,
}

impl Setting {
    fn initial(pair: Pair) -> Self {
        match pair {
            Pair::Mach4Ac => Self::Mach4 {
                rollover: Rollover::Machine,
            },
            Pair::FanucLathe | Pair::Tormach8L => Self::Turn {
                thread_cycle: false,
            },
            Pair::HncReview => Self::Review,
            _ => Self::Mill {
                optional_stop: false,
            },
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Mill { optional_stop } => Self::Mill {
                optional_stop: !optional_stop,
            },
            Self::Turn { thread_cycle } => Self::Turn {
                thread_cycle: !thread_cycle,
            },
            Self::Mach4 { rollover } => Self::Mach4 {
                rollover: match rollover {
                    Rollover::Machine => Rollover::Wrap360,
                    Rollover::Wrap360 => Rollover::Unwrapped,
                    Rollover::Unwrapped => Rollover::Machine,
                },
            },
            Self::Review => Self::Review,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub(crate) pair: Pair,
    pub(crate) work_offset: u16,
    pub(crate) precision: Precision,
    pub(crate) setting: Setting,
}

impl Profile {
    pub fn new(process: Process) -> Self {
        Self::for_pair(process.menu().0)
    }

    pub(crate) fn for_pair(pair: Pair) -> Self {
        Self {
            pair,
            work_offset: 1,
            precision: Precision::Metric,
            setting: Setting::initial(pair),
        }
    }

    pub fn validate(self, process: Process) -> Result<(), String> {
        if !process.pairs().any(|item| item == self.pair) {
            return Err(format!(
                "Профиль «{}» не подходит для выбранного процесса и осей",
                self.label()
            ));
        }
        let max = self.pair.max_wcs();
        if !(1..=max).contains(&self.work_offset) {
            return Err(format!(
                "{}: смещение WCS №{} вне диапазона 1…{max}",
                self.label(),
                self.work_offset
            ));
        }
        if self.pair == Pair::HncReview && self.precision != Precision::Metric {
            return Err("HNC-848-D: обзор только в миллиметрах".into());
        }
        if std::mem::discriminant(&self.setting)
            != std::mem::discriminant(&Setting::initial(self.pair))
        {
            return Err(format!("{}: несовместимые настройки поста", self.label()));
        }
        Ok(())
    }

    pub fn label(self) -> &'static str {
        self.pair.label()
    }

    pub(crate) fn offset(self) -> String {
        self.pair.offset_name(self.work_offset)
    }

    pub(crate) fn step(self, delta: i16) -> Option<Self> {
        let work_offset = self.work_offset.checked_add_signed(delta)?;
        (1..=self.pair.max_wcs())
            .contains(&work_offset)
            .then_some(Self {
                work_offset,
                ..self
            })
    }

    pub(crate) fn option(self) -> (&'static str, &'static str) {
        match self.setting {
            Setting::Mill { optional_stop } => (
                "При смене T",
                if optional_stop {
                    "Стоп M1"
                } else {
                    "Без M1"
                },
            ),
            Setting::Turn { thread_cycle } => (
                "Резьба",
                match (thread_cycle, self.pair) {
                    (true, _) => "Цикл G76",
                    (false, Pair::Tormach8L) => "Проходы G33",
                    (false, _) => "Проходы G32",
                },
            ),
            Setting::Mach4 { rollover } => (
                "Отсчёт C",
                match rollover {
                    Rollover::Machine => "По станку",
                    Rollover::Wrap360 => "0…360°",
                    Rollover::Unwrapped => "Без свёртки",
                },
            ),
            Setting::Review => ("Только обзор", "1 инструмент"),
        }
    }

    pub fn summary(self) -> String {
        let (post, machine) = self.pair.files();
        let (title, option) = self.option();
        let (mode, limit) = self.pair.limits();
        format!(
            "{} · {post} / {machine} · {} · {} · {title}: {option} · {mode} · {limit} · офлайн, без УП",
            self.label(),
            self.offset(),
            self.precision.label()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_are_process_specific_and_all_ui_settings_round_trip() {
        let processes = Axes::ALL
            .map(Process::Mill)
            .into_iter()
            .chain([Process::Turn]);
        for process in processes.clone() {
            assert!(Profile::new(process).validate(process).is_ok());
            assert!(process.pairs().count() >= 2);
            for pair in process.pairs() {
                let mut profile = Profile::for_pair(pair);
                for other in processes.clone() {
                    assert_eq!(profile.validate(other).is_ok(), other == process);
                }
                assert!(profile.step(-1).is_none());
                profile.work_offset = pair.max_wcs();
                assert!(profile.step(1).is_none());
                for _ in 0..3 {
                    profile.setting = profile.setting.next();
                    let json = serde_json::to_vec(&profile).unwrap();
                    let decoded: Profile = serde_json::from_slice(&json).unwrap();
                    assert_eq!(profile, decoded);
                    decoded.validate(process).unwrap();
                }
                for slot in [0, pair.max_wcs() + 1, u16::MAX] {
                    profile.work_offset = slot;
                    assert!(profile.validate(process).is_err());
                }
            }
        }
    }

    #[test]
    fn offsets_are_not_generic_g_code_numbers() {
        assert_eq!(Pair::FanucVmc.offset_name(6), "G59");
        assert_eq!(Pair::Hrt210.offset_name(105), "G154 P99");
        assert_eq!(Pair::MicroArc.offset_name(10), "G54.1 P10");
        assert_eq!(Pair::Mach4Ac.offset_name(10), "G54.1 P4");
        assert_eq!(Pair::Tormach8L.offset_name(9), "G59.3");
    }

    #[test]
    fn turning_thread_passes_follow_the_dialect_not_the_machine_units() {
        for (pair, passes) in [
            (Pair::FanucLathe, "Проходы G32"),
            (Pair::Tormach8L, "Проходы G33"),
        ] {
            let mut turn = Profile::for_pair(pair);
            assert_eq!(turn.option().1, passes);
            turn.setting = turn.setting.next();
            assert_eq!(turn.option().1, "Цикл G76");
            turn.precision = Precision::Inch;
            turn.validate(Process::Turn).unwrap();
            turn.setting = turn.setting.next();
            assert_eq!(turn.option().1, passes);
        }
    }

    #[test]
    fn reject_foreign_options_and_unknown_fields() {
        let mut turn = Profile::new(Process::Turn);
        turn.setting = Setting::Mill {
            optional_stop: true,
        };
        assert!(turn.validate(Process::Turn).is_err());
        let mut data = serde_json::to_value(Profile::new(Process::Turn)).unwrap();
        data["setting"]["Turn"]["unexpected"] = true.into();
        assert!(serde_json::from_value::<Profile>(data).is_err());
        let mut data = serde_json::to_value(Profile::new(Process::Turn)).unwrap();
        data["rtcp"] = true.into();
        assert!(serde_json::from_value::<Profile>(data).is_err());
    }

    #[test]
    fn hnc_review_cannot_claim_rtcp_or_select_an_inch_program() {
        let mut review = Profile::for_pair(Pair::HncReview);
        assert!(review.summary().contains("не принято"));
        assert!(review.summary().contains("без УП"));
        review.precision = Precision::Inch;
        assert!(review.validate(Process::Mill(Axes::Five)).is_err());
    }
}
