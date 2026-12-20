//! Offline stepped-shaft draft from CamCraft's X1 design and standard lathe geometry.
mod plan;

use crate::post::{Process, Profile};
pub use plan::{Plan, Xz};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, sync::Arc};

const HISTORY_LIMIT: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Cycle {
    All,
    Face,
    Rough,
    Finish,
}

impl Cycle {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Все",
            Self::Face => "Торец",
            Self::Rough => "Черновая",
            Self::Finish => "Чистовая",
        }
    }

    pub fn scope(self) -> &'static str {
        match self {
            Self::All => "Торец → черновая → чистовая",
            Self::Face => "Только торцевание",
            Self::Rough => "Черновая · торец уже снят по условию",
            Self::Finish => "Чистовая · черновая выполнена по условию",
        }
    }
}

/// X is a diameter. Depth, nose, clearance and the finish allowance are
/// physical distances. The finished front face is Z0, the grip is at −Z.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    pub profile: Profile,
    pub cycle: Cycle,
    pub stock_diameter: f64,
    pub stock_length: f64,
    pub grip: f64,
    pub face_stock: f64,
    pub body_diameter: f64,
    pub length: f64,
    pub neck_diameter: f64,
    pub neck_length: f64,
    pub nose_radius: f64,
    pub clearance: f64,
    pub depth: f64,
    pub leave: f64,
    pub rough_feed: f64,
    pub finish_feed: f64,
    pub rpm: f64,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            profile: Profile::new(Process::Turn),
            cycle: Cycle::All,
            stock_diameter: 56.,
            stock_length: 116.,
            grip: 24.,
            face_stock: 2.,
            body_diameter: 46.,
            length: 78.,
            neck_diameter: 30.,
            neck_length: 34.,
            nose_radius: 0.8,
            clearance: 3.,
            depth: 1.2,
            leave: 0.2,
            rough_feed: 0.2,
            finish_feed: 0.1,
            rpm: 800.,
        }
    }
}

impl Setup {
    pub fn stock_start(self) -> f64 {
        self.face_stock - self.stock_length
    }

    pub fn jaw_z(self) -> f64 {
        self.stock_start() + self.grip
    }

    pub fn surface_speed(self) -> f64 {
        std::f64::consts::PI * self.stock_diameter * self.rpm / 1000.
    }

    fn validate(self) -> Result<(), String> {
        self.profile.validate(Process::Turn)?;
        // Bounds of the teaching example, not limits for a particular machine.
        for (label, value, low, high) in [
            ("Диаметр прутка", self.stock_diameter, 10., 200.),
            ("Длина прутка", self.stock_length, 30., 500.),
            ("Зажим", self.grip, 5., 100.),
            ("Припуск торца", self.face_stock, 0.1, 5.),
            ("Диаметр корпуса", self.body_diameter, 6., 195.),
            ("Длина обработки", self.length, 10., 400.),
            ("Диаметр шейки", self.neck_diameter, 2., 190.),
            ("Длина шейки", self.neck_length, 3., 300.),
            ("Радиус вершины", self.nose_radius, 0.2, 2.),
            ("Зазор", self.clearance, 0.5, 10.),
            ("Глубина прохода", self.depth, 0.05, 4.),
            ("Чистовой припуск", self.leave, 0.05, 1.),
            ("Подача торца и черновой, мм/об", self.rough_feed, 0.02, 0.6),
            ("Подача чистовой, мм/об", self.finish_feed, 0.01, 0.4),
            ("Обороты, об/мин", self.rpm, 50., 3000.),
        ] {
            if !(low..=high).contains(&value) {
                return Err(format!("{label}: для эскиза допустимо {low}–{high}."));
            }
            if value != (value * 1000.).round() / 1000. {
                return Err(format!(
                    "{label}: укажите не более трёх знаков после запятой."
                ));
            }
        }
        if self.depth > 2. * self.nose_radius {
            return Err("Глубина прохода больше двух радиусов вершины. Уменьшите ap.".into());
        }
        if self.leave > self.depth {
            return Err("Чистовой припуск не должен превышать глубину прохода.".into());
        }
        let room = self.nose_radius + self.leave;
        if self.body_diameter + 2. * room >= self.stock_diameter {
            return Err("Пруток мал для диаметра корпуса, галтели и припуска.".into());
        }
        if self.neck_diameter + 2. * room >= self.body_diameter {
            return Err("Уменьшите диаметр шейки: нет места для галтели и припуска.".into());
        }
        if self.neck_length <= room || self.length - self.neck_length <= room {
            return Err("Обе ступени должны быть длиннее радиуса вершины с припуском.".into());
        }
        if -self.length <= self.jaw_z() + self.clearance {
            return Err(
                "Обработка заходит в зону зажима с зазором. Увеличьте вылет прутка.".into(),
            );
        }
        Ok(())
    }
}

/// Only the setup is persistent. Geometry is rebuilt transactionally on
/// load, accepted edits and history changes, never in the paint callback.
pub struct Job {
    pub setup: Setup,
    pub plan: Arc<Plan>,
    undo: VecDeque<Setup>,
    redo: Vec<Setup>,
}

impl Job {
    pub fn new(setup: Setup) -> Result<Self, String> {
        Ok(Self {
            setup,
            plan: Arc::new(Plan::build(setup)?),
            undo: VecDeque::new(),
            redo: Vec::new(),
        })
    }

    fn commit(&mut self, setup: Setup) -> Result<Setup, String> {
        self.plan = Arc::new(Plan::build(setup)?);
        Ok(std::mem::replace(&mut self.setup, setup))
    }

    fn remember(&mut self, setup: Setup) {
        if self.undo.len() >= HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(setup);
    }

    pub fn apply(&mut self, setup: Setup) -> Result<(), String> {
        if setup != self.setup {
            let previous = self.commit(setup)?;
            self.remember(previous);
            self.redo.clear();
        }
        Ok(())
    }

    pub fn undo(&mut self) -> Result<(), String> {
        let setup = self.undo.back().copied().ok_or("Нет действия для отмены")?;
        let previous = self.commit(setup)?;
        self.undo.pop_back();
        self.redo.push(previous);
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), String> {
        let setup = self
            .redo
            .last()
            .copied()
            .ok_or("Нет действия для повтора")?;
        let previous = self.commit(setup)?;
        self.redo.pop();
        self.remember(previous);
        Ok(())
    }

    pub fn summary(&self) -> String {
        let s = self.setup;
        format!(
            "Учебный профиль XZ (X — диаметр, мм). {}. Пруток Ø{} × {}, зажим {}, торец +{}. \
             Вал Ø{} на длине {}, в том числе шейка Ø{} × {}. Вершина R{}, зазор {}, ap {}, \
             припуск {}. {} об/мин, торец и черновая {} мм/об, чистовая {} мм/об. \
             Проходов: {}, по подаче {:.1} мм за {:.1} с. Профиль: {}. Без проверки столкновений и вывода УП.",
            s.cycle.scope(),
            s.stock_diameter,
            s.stock_length,
            s.grip,
            s.face_stock,
            s.body_diameter,
            s.length,
            s.neck_diameter,
            s.neck_length,
            s.nose_radius,
            s.clearance,
            s.depth,
            s.leave,
            s.rpm,
            s.rough_feed,
            s.finish_feed,
            self.plan.passes.len(),
            self.plan.feed_mm,
            self.plan.feed_seconds,
            s.profile.label(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepped_shaft_has_separate_nose_tangent_passes_and_air_only_rapids() {
        let s = Setup::default();
        let job = Job::new(s).unwrap();
        let p = &job.plan;
        assert_eq!(p.count(Cycle::Face), 2);
        assert_eq!(p.count(Cycle::Rough), 4 + 7);
        assert_eq!(p.count(Cycle::Finish), 2);
        let mut prior_radius = s.stock_diameter / 2.;
        for pass in &p.passes {
            for [a, b] in pass.rapids(p.home) {
                let radial_gap = (a.x.min(b.x) - s.stock_diameter) * 0.5;
                let axial_gap = a.z.min(b.z) - s.face_stock;
                assert!(radial_gap.max(axial_gap) + 1e-9 >= s.nose_radius + s.clearance);
            }
            let [start, corner, end] = pass.feed;
            assert!(corner.z - s.nose_radius > s.jaw_z() + s.clearance);
            if pass.cycle == Cycle::Rough {
                let radius = corner.x / 2. - s.nose_radius;
                assert!(prior_radius > radius && prior_radius - radius <= s.depth + 1e-9);
                assert!(radius >= s.neck_diameter / 2. + s.leave - 1e-9);
                assert_eq!(start.x, corner.x);
                assert_eq!(corner.z, end.z);
                prior_radius = radius;
            }
        }
        assert!((prior_radius - s.neck_diameter / 2. - s.leave).abs() < 1e-9);
        let corners = p
            .passes
            .iter()
            .filter(|p| p.cycle == Cycle::Finish)
            .map(|p| p.feed[1])
            .collect::<Vec<_>>();
        assert_eq!(
            corners,
            [
                Xz {
                    x: s.body_diameter + 2. * s.nose_radius,
                    z: -s.length + s.nose_radius
                },
                Xz {
                    x: s.neck_diameter + 2. * s.nose_radius,
                    z: -s.neck_length + s.nose_radius
                },
            ]
        );
    }

    #[test]
    fn facing_uses_radius_for_distance_and_revolutions_for_timing() {
        let s = Setup {
            cycle: Cycle::Face,
            face_stock: 1.,
            ..Setup::default()
        };
        let mut job = Job::new(s).unwrap();
        assert_eq!(job.plan.passes.len(), 1);
        let pass = job.plan.passes[0];
        assert_eq!(
            pass.feed[1],
            Xz {
                x: 0.,
                z: s.nose_radius
            }
        );
        let mm = job.plan.home.x / 2. + job.plan.home.z - s.nose_radius;
        assert!((job.plan.feed_mm - mm).abs() < 1e-9);
        let seconds = mm * 60. / (s.rpm * s.rough_feed);
        assert!((job.plan.feed_seconds - seconds).abs() < 1e-9);
        job.apply(Setup {
            rpm: s.rpm * 2.,
            ..s
        })
        .unwrap();
        assert!((job.plan.feed_seconds * 2. - seconds).abs() < 1e-9);
        assert_eq!(job.plan.passes[0], pass);
    }

    #[test]
    fn refusal_preserves_geometry_and_history() {
        let s = Setup::default();
        let mut job = Job::new(s).unwrap();
        let changed = Setup {
            cycle: Cycle::Finish,
            ..s
        };
        job.apply(changed).unwrap();
        assert_eq!(job.plan.passes.len(), 2);
        job.undo().unwrap();
        let good = job.plan.clone();
        job.apply(s).unwrap();
        assert!(job.apply(Setup { grip: 46., ..s }).is_err());
        assert_eq!(job.setup, s);
        assert!(Arc::ptr_eq(&good, &job.plan));
        job.redo().unwrap();
        assert_eq!(job.setup, changed);
        job.undo().unwrap();
        job.apply(Setup {
            cycle: Cycle::Rough,
            ..s
        })
        .unwrap();
        assert_eq!(job.plan.count(Cycle::Rough), job.plan.passes.len());
        assert!(job.redo().is_err());
    }

    #[test]
    fn setup_roundtrip_replans_and_refuses_malformed_or_incompatible_data() {
        let s = Setup::default();
        let mut data = serde_json::to_value(s).unwrap();
        let restored: Setup = serde_json::from_value(data.clone()).unwrap();
        assert_eq!(Job::new(restored).unwrap().setup, s);
        data["paths"] = serde_json::json!([]);
        assert!(serde_json::from_value::<Setup>(data).is_err());
        let mill = Profile::new(Process::Mill(crate::post::Axes::Three));
        for bad in [
            Setup { profile: mill, ..s },
            Setup {
                depth: f64::NAN,
                ..s
            },
            Setup {
                stock_diameter: f64::INFINITY,
                ..s
            },
            Setup {
                body_diameter: s.stock_diameter,
                ..s
            },
            Setup {
                neck_length: s.length,
                ..s
            },
            Setup { rpm: 0., ..s },
            Setup {
                nose_radius: 0.4,
                ..s
            },
            Setup {
                finish_feed: -1.,
                ..s
            },
        ] {
            assert!(Job::new(bad).is_err());
        }
        let too_many = Setup {
            depth: 0.05,
            leave: 0.05,
            ..s
        };
        assert!(Job::new(too_many).err().unwrap().contains("128"));
    }
}
