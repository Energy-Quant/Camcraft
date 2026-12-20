//! Rectangular stock and top-face work origins from standard three-axis milling practice.
use super::{Job, Setup, accessories};
use crate::post::Axes;
use camcraft_geometry::geometry::{Aabb, Point3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Origin {
    #[default]
    Center,
    Corner,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StockSpec {
    pub side_mm: f64,
    pub origin: Origin,
}

impl StockSpec {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if !(0.0..=100.0).contains(&self.side_mm) {
            return Err("Боковой припуск должен быть от 0 до 100 мм на сторону.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Blank {
    pub bounds: Aabb,
    pub origin: Point3,
}

impl Blank {
    pub(crate) fn local(&self, p: Point3) -> Point3 {
        Point3::new(
            p.x - self.origin.x,
            p.y - self.origin.y,
            p.z - self.origin.z,
        )
    }

    pub(crate) fn model(&self, p: Point3) -> Point3 {
        Point3::new(
            p.x + self.origin.x,
            p.y + self.origin.y,
            p.z + self.origin.z,
        )
    }

    pub(crate) fn size(&self) -> [f64; 3] {
        let (lo, hi) = (self.bounds.min, self.bounds.max);
        [hi.x - lo.x, hi.y - lo.y, hi.z - lo.z]
    }
}

impl Job {
    pub(super) fn part_bounds(&self) -> Result<Aabb, String> {
        self.bounds
            .get_or_init(|| accessories::bounds(&self.part))
            .ok_or_else(|| "Не определены габариты детали.".into())
    }

    pub(crate) fn blank(&self) -> Result<Blank, String> {
        self.setup.blank(self.part_bounds()?)
    }
}

fn valid_box(bounds: Aabb) -> bool {
    let (lo, hi) = (bounds.min, bounds.max);
    [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)]
        .into_iter()
        .all(|(a, b)| a >= -1e6 && b <= 1e6 && a < b && (a as f32) < b as f32)
}

impl Setup {
    pub(crate) fn blank(&self, part: Aabb) -> Result<Blank, String> {
        self.stock.validate()?;
        if !valid_box(part) {
            return Err(
                "Для заготовки нужна объёмная деталь с координатами в пределах ±1 000 000 мм."
                    .into(),
            );
        }
        let side = if self.axes == Axes::Three {
            self.stock.side_mm
        } else {
            0.0
        };
        let (lo, hi) = (part.min, part.max);
        let top = hi.z + self.cut.ap;
        if !self.cut.ap.is_finite()
            || self.cut.ap <= 0.0
            || top <= hi.z
            || top as f32 <= hi.z as f32
        {
            return Err(
                "Верх заготовки с припуском ap должен быть выше детали с учётом точности сцены."
                    .into(),
            );
        }
        let bounds = Aabb {
            min: Point3::new(lo.x - side, lo.y - side, lo.z),
            max: Point3::new(hi.x + side, hi.y + side, top),
        };
        if !valid_box(bounds) {
            return Err("Координаты заготовки должны быть в пределах ±1 000 000 мм.".into());
        }
        let origin = match self.stock.origin {
            Origin::Center => Point3::new((lo.x + hi.x) / 2., (lo.y + hi.y) / 2., top),
            Origin::Corner => Point3::new(bounds.min.x, bounds.min.y, top),
        };
        Ok(Blank { bounds, origin })
    }

    /// Only the blank footprint changes the plate and jaws. Keep nominal model Z.
    pub(super) fn fixture_bounds(&self, part: Aabb) -> Result<Aabb, String> {
        if self.axes != Axes::Three || self.stock.side_mm == 0.0 {
            return Ok(part);
        }
        let mut bounds = self.blank(part)?.bounds;
        bounds.max.z = part.max.z;
        Ok(bounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mill::Command;
    use crate::surfaces::{demo, recognize};
    use std::sync::Arc;

    fn job() -> Job {
        Job::new(Arc::new(recognize(&demo().meshes).unwrap()))
    }

    fn offset_box() -> Aabb {
        Aabb {
            min: Point3::new(10., -60., 7.),
            max: Point3::new(30., -10., 12.),
        }
    }

    #[test]
    fn work_origins_translate_without_moving_model_geometry() {
        let mut setup = job().setup;
        setup.cut.ap = 1.5;
        setup.stock.side_mm = 2.;
        for (origin, zero) in [
            (Origin::Center, Point3::new(20., -35., 13.5)),
            (Origin::Corner, Point3::new(8., -62., 13.5)),
        ] {
            setup.stock.origin = origin;
            let part = offset_box();
            let blank = setup.blank(part).unwrap();
            assert_eq!(blank.size(), [24., 54., 6.5]);
            assert_eq!(blank.bounds.min, Point3::new(8., -62., 7.));
            assert_eq!(blank.bounds.max, Point3::new(32., -8., 13.5));
            assert_eq!(blank.local(zero), Point3::new(0., 0., 0.));
            for p in [part.min, part.max, blank.bounds.min, blank.bounds.max] {
                assert_eq!(blank.model(blank.local(p)), p);
            }
        }
    }

    #[test]
    fn rejects_flat_or_unrepresentable_stock() {
        let mut setup = job().setup;
        let mut part = offset_box();
        part.max.z = part.min.z;
        assert!(setup.blank(part).is_err());
        part = offset_box();
        part.max.x = 1e6;
        setup.stock.side_mm = 1.;
        assert!(setup.blank(part).is_err());
        for ap in [0., -1., f64::NAN, f64::INFINITY, 1e-9] {
            setup.cut.ap = ap;
            assert!(setup.blank(offset_box()).is_err());
        }
    }

    #[test]
    fn plate_and_jaw_opening_use_the_same_expanded_footprint() {
        let mut job = job();
        let mut fixture = job.setup.accessories;
        fixture.plate = true;
        fixture.jaws = true;
        job.apply(Command::Accessories(fixture)).unwrap();
        let original = job.fixture_dimensions().unwrap();
        job.apply(Command::Stock(StockSpec {
            side_mm: 3.,
            origin: Origin::Center,
        }))
        .unwrap();
        let part = job.part_bounds().unwrap();
        let bounds = job.setup.fixture_bounds(part).unwrap();
        assert_eq!(
            bounds.min,
            Point3::new(part.min.x - 3., part.min.y - 3., part.min.z)
        );
        assert_eq!(
            bounds.max,
            Point3::new(part.max.x + 3., part.max.y + 3., part.max.z)
        );
        let sizes = job.fixture_dimensions().unwrap();
        assert_eq!(sizes, original.map(|v| v + 6.));
        let boxes = fixture.boxes(bounds).unwrap();
        assert_eq!(boxes[2].1.min.y - boxes[1].1.max.y, sizes[2]);
        assert_eq!(
            job.overlay.as_ref().unwrap().fixture,
            fixture.wires(bounds).unwrap()
        );
        job.apply(Command::Build).unwrap();
        assert_eq!(job.motion.unwrap().fixture_count, 3);
    }

    #[test]
    fn stock_edits_invalidate_both_derived_results_and_undo_rebuilds_them() {
        let mut job = job();
        job.apply(Command::Build).unwrap();
        let path = job.path.clone().unwrap();
        let motion = job.motion.unwrap();
        let old = job.setup;
        for side_mm in [-0.1, 100.1, f64::NAN, f64::INFINITY] {
            assert!(
                job.apply(Command::Stock(StockSpec {
                    side_mm,
                    origin: Origin::Corner
                }))
                .is_err()
            );
            assert_eq!(job.setup, old);
            assert!(Arc::ptr_eq(job.path.as_ref().unwrap(), &path));
            assert_eq!(job.motion, Some(motion));
        }
        job.apply(Command::Stock(StockSpec {
            side_mm: 2.,
            origin: Origin::Corner,
        }))
        .unwrap();
        assert!(!job.setup.build && job.path.is_none() && job.motion.is_none());
        job.apply(Command::Undo).unwrap();
        assert_eq!(job.setup, old);
        assert_eq!(job.path.as_deref(), Some(path.as_ref()));
        assert_eq!(job.motion, Some(motion));
        job.apply(Command::Redo).unwrap();
        assert!(!job.setup.build && job.path.is_none() && job.motion.is_none());
    }
}
