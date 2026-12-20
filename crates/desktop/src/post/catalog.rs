//! Offline subset of CamCraft's posting_files.rs and site/content/guide/multi-axis.
//! The file names are references for the operator, never paths supplied by a project.
use super::{Axes, Process};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Pair {
    FanucVmc,
    HaasVf2,
    LinuxCnc,
    Grbl,
    MicroArc,
    Hrt210,
    LinuxA,
    GrblHalA,
    Mach4Ac,
    FanucIndexed,
    FanucAb,
    HncReview,
    FanucLathe,
    Tormach8L,
}

impl Process {
    // The first choice is always present, even for an empty new project.
    pub(super) fn menu(self) -> (Pair, &'static [Pair]) {
        use Pair::*;
        match self {
            Self::Mill(Axes::Three) => (FanucVmc, &[HaasVf2, LinuxCnc, Grbl]),
            Self::Mill(Axes::Four) => (MicroArc, &[Hrt210, LinuxA, GrblHalA]),
            Self::Mill(Axes::Indexed) => (Mach4Ac, &[FanucIndexed]),
            Self::Mill(Axes::Five) => (FanucAb, &[HncReview]),
            Self::Turn => (FanucLathe, &[Tormach8L]),
        }
    }

    pub(crate) fn pairs(self) -> impl Iterator<Item = Pair> {
        let (first, others) = self.menu();
        std::iter::once(first).chain(others.iter().copied())
    }
}

impl Pair {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::FanucVmc => "Fanuc · VMC",
            Self::HaasVf2 => "Haas · VF-2",
            Self::LinuxCnc => "LinuxCNC",
            Self::Grbl => "Grbl 1.1",
            Self::MicroArc => "770MX · microARC",
            Self::Hrt210 => "Haas · HRT210",
            Self::LinuxA => "LinuxCNC · A",
            Self::GrblHalA => "grblHAL · 3+1",
            Self::Mach4Ac => "Mach4 · AC",
            Self::FanucIndexed => "Fanuc · AB 3+2",
            Self::FanucAb => "Fanuc · AB 5 осей",
            Self::HncReview => "HNC-848-D · обзор",
            Self::FanucLathe => "Fanuc Lathe · A",
            Self::Tormach8L => "PathPilot · 8L",
        }
    }

    // (post, machine) under assets/{posts,machines}, except the separate
    // examples/hnc848d-review pair, which is not a production dialect.
    pub(crate) fn files(self) -> (&'static str, &'static str) {
        match self {
            Self::FanucVmc => ("fanuc.cps", "vmc.mch"),
            Self::HaasVf2 => ("haas.cps", "haas-vf2.mch"),
            Self::LinuxCnc => ("linuxcnc.cps", "linuxcnc-3axis.mch"),
            Self::Grbl => ("grbl.cps", "grbl-3axis.mch"),
            Self::MicroArc => ("tormach.cps", "tormach-770mx-microarc4.mch"),
            Self::Hrt210 => ("haas.cps", "haas-vf2-hrt210.mch"),
            Self::LinuxA => ("linuxcnc.cps", "linuxcnc-4axis.mch"),
            Self::GrblHalA => ("grblhal.cps", "grblhal-4axis.mch"),
            Self::Mach4Ac => ("mach4.cps", "ac-trunnion-mach4.mch"),
            Self::FanucIndexed | Self::FanucAb => ("fanuc.cps", "tilthead.mch"),
            Self::HncReview => ("hnc848d.cps", "review.mch"),
            Self::FanucLathe => ("fanuc-lathe.cps", "lathe.mch"),
            Self::Tormach8L => ("tormach-lathe.cps", "tormach-8l.mch"),
        }
    }

    // WorkOffset is one-based, not a G-code number (docs/CNC-INTERMEDIATE.md).
    pub(crate) fn max_wcs(self) -> u16 {
        match self {
            Self::LinuxCnc | Self::LinuxA | Self::Tormach8L => 9,
            Self::HaasVf2 | Self::Hrt210 => 105,
            Self::MicroArc => 500,
            Self::Mach4Ac => 254,
            Self::FanucVmc
            | Self::FanucIndexed
            | Self::FanucAb
            | Self::FanucLathe
            | Self::HncReview
            | Self::Grbl
            | Self::GrblHalA => 6,
        }
    }

    // Display only. PathPilot mill's P is the index itself, unlike Mach4.
    pub(super) fn offset_name(self, slot: u16) -> String {
        if !(1..=self.max_wcs()).contains(&slot) {
            return "WCS вне диапазона".into();
        }
        if slot <= 6 {
            return format!("G{}", 53 + slot);
        }
        match self {
            Self::HaasVf2 | Self::Hrt210 => format!("G154 P{}", slot - 6),
            Self::Mach4Ac => format!("G54.1 P{}", slot - 6),
            Self::MicroArc if slot >= 10 => format!("G54.1 P{slot}"),
            _ => format!("G59.{}", slot - 6),
        }
    }

    // Immutable requirements: no UI switch can assert an installed RTCP option.
    pub(crate) fn limits(self) -> (&'static str, &'static str) {
        match self {
            Self::FanucVmc | Self::HaasVf2 => ("XYZ · без RTCP", "Проверить ход и отвод Z"),
            Self::LinuxCnc => ("XYZ · без RTCP", "Не задан отвод Z"),
            Self::Grbl => ("XYZ · без RTCP", "Без метчика и щупа"),
            Self::MicroArc => ("A · 3+1 и G93 · 360 °/мин", "Y0 Z0 на оси · без RTCP"),
            Self::Hrt210 => ("A · 3+1 и G93 · 4 500 °/мин", "Y0 Z0 на оси · без RTCP"),
            Self::LinuxA => ("A · 3+1 и G93 · без сброса", "Y0 Z0 на оси · без RTCP"),
            Self::GrblHalA => ("A ±180° · только индекс", "Без RTCP · измерить ось"),
            Self::Mach4Ac => ("Индекс AC · без RTCP", "Центры осей условные"),
            Self::FanucIndexed => ("Индекс AB · нужен RTCP", "Опция не подтверждена"),
            Self::FanucAb => ("AB ±120° · нужен RTCP", "Опция не подтверждена"),
            Self::HncReview => ("XYZAC · RTCP условный", "Только обзор · не принято"),
            Self::FanucLathe => ("ZX · X по диаметру", "G99 · только система A"),
            Self::Tormach8L => ("ZX · X по диаметру", "G95 · подача на оборот"),
        }
    }
}
