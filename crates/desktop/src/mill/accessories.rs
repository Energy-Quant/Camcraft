//! Parametric workholding and face references from CamCraft's workbench design (B6, C5).
use crate::surfaces::Part;
use camcraft_geometry::geometry::{Aabb, Point3};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Millimetres in model coordinates. The selected face lives only in Setup;
/// these flags never hold another, potentially stale, index into the part.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accessories {
    pub plate: bool,
    pub jaws: bool,
    pub margin: f64,
    pub thickness: f64,
    pub jaw_height: f64,
    pub jaw_depth: f64,
    pub clearance: f64,
    pub point: bool,
    pub axis: bool,
    pub plane: bool,
    pub offset: f64,
    pub outline: bool,
}

impl Default for Accessories {
    fn default() -> Self {
        Self {
            plate: false,
            jaws: false,
            margin: 15.,
            thickness: 8.,
            jaw_height: 6.,
            jaw_depth: 10.,
            clearance: 0.,
            point: false,
            axis: false,
            plane: false,
            offset: 0.,
            outline: false,
        }
    }
}

impl Accessories {
    pub(super) fn without_datums(self) -> Self {
        Self {
            point: false,
            axis: false,
            plane: false,
            offset: 0.,
            outline: false,
            ..self
        }
    }

    pub(super) fn validate(self) -> Result<(), String> {
        for (name, value) in [
            ("Выпуск плиты", self.margin),
            ("Толщина плиты", self.thickness),
            ("Высота губок", self.jaw_height),
            ("Глубина губок", self.jaw_depth),
        ] {
            if !(0.1..=1000.).contains(&value) {
                return Err(format!("{name}: допустимо от 0,1 до 1000 мм."));
            }
        }
        if !(0.0..=1000.).contains(&self.clearance) {
            return Err("Отступ губки от габарита: допустимо от 0 до 1000 мм.".into());
        }
        if self.jaws && !self.plate {
            return Err("Губкам нужна опорная плита.".into());
        }
        if self.jaws && self.jaw_depth + self.clearance > self.margin {
            return Err(
                "Губки выходят за плиту. Увеличьте выпуск или уменьшите отступ и глубину.".into(),
            );
        }
        if !(-1000.0..=1000.).contains(&self.offset) {
            return Err("Смещение плоскости должно быть от −1000 до 1000 мм.".into());
        }
        if !self.plane && self.offset != 0. {
            return Err("Для смещения включите опорную плоскость.".into());
        }
        Ok(())
    }

    pub fn summary(self) -> String {
        let mut items = Vec::new();
        if self.plate {
            items.push(format!(
                "плита {} мм, выпуск {} мм",
                self.thickness, self.margin
            ));
            if self.jaws {
                items.push(format!(
                    "губки: высота {}, глубина {}, отступ {} мм",
                    self.jaw_height, self.jaw_depth, self.clearance
                ));
            }
            items.push("проверка габаритов оснастки при построении проходов".into());
        } else {
            items.push("без крепления".into());
        }
        if self.point {
            items.push("центр площади".into());
        }
        if self.axis {
            items.push("ось".into());
        }
        if self.plane {
            items.push(format!("плоскость со смещением {} мм", self.offset));
        }
        if self.outline {
            items.push("граница".into());
        }
        items.join(" · ")
    }

    /// The top of the plate is at the lowest model Z, the jaws open along Y.
    /// Both the motion check and the drawing use these model-space envelopes.
    pub(super) fn boxes(self, bounds: Aabb) -> Result<Vec<(&'static str, Aabb)>, String> {
        self.validate()?;
        if !self.plate {
            return Ok(Vec::new());
        }
        let (lo, hi) = (bounds.min, bounds.max);
        let m = self.margin;
        let mut boxes = vec![(
            "Плита",
            Aabb {
                min: Point3::new(lo.x - m, lo.y - m, lo.z - self.thickness),
                max: Point3::new(hi.x + m, hi.y + m, lo.z),
            },
        )];
        if self.jaws {
            let front = lo.y - self.clearance;
            let back = hi.y + self.clearance;
            for (name, a, b) in [
                ("Передняя губка", front - self.jaw_depth, front),
                ("Задняя губка", back, back + self.jaw_depth),
            ] {
                boxes.push((
                    name,
                    Aabb {
                        min: Point3::new(lo.x, a, lo.z),
                        max: Point3::new(hi.x, b, lo.z + self.jaw_height),
                    },
                ));
            }
        }
        Ok(boxes)
    }

    pub(super) fn wires(self, bounds: Aabb) -> Result<Vec<[f32; 3]>, String> {
        let boxes = self.boxes(bounds)?;
        let mut lines = Vec::with_capacity(boxes.len() * 24);
        for (_, envelope) in boxes {
            box_edges(&mut lines, envelope.min, envelope.max)?;
        }
        Ok(lines)
    }
}

impl super::Job {
    /// Read the same envelope the drawing used, not a second measurement per frame.
    pub(crate) fn fixture_dimensions(&self) -> Option<[f64; 3]> {
        let value = self.setup.accessories;
        let part = self.bounds.get().copied().flatten()?;
        let b = self.setup.fixture_bounds(part).ok()?;
        let y = b.max.y - b.min.y;
        value.plate.then_some([
            b.max.x - b.min.x + 2. * value.margin,
            y + 2. * value.margin,
            y + 2. * value.clearance,
        ])
    }
}

/// Use all faces, not the selected one. Part is immutable for the lifetime of a job.
pub(super) fn bounds(part: &Part) -> Option<Aabb> {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for vertex in (0..part.faces.len()).flat_map(|i| part.highlight(i)) {
        let p = Vec3::from_array(vertex);
        if !p.is_finite() {
            return None;
        }
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let point = |p: Vec3| Point3::new(p.x.into(), p.y.into(), p.z.into());
    (lo.is_finite() && hi.is_finite()).then(|| Aabb {
        min: point(lo),
        max: point(hi),
    })
}

// Twelve independent segments: no diagonal triangulation seams and no material.
fn box_edges(lines: &mut Vec<[f32; 3]>, min: Point3, max: Point3) -> Result<(), String> {
    let lo = [min.x as f32, min.y as f32, min.z as f32];
    let hi = [max.x as f32, max.y as f32, max.z as f32];
    if lo
        .iter()
        .zip(hi)
        .any(|(&a, b)| !a.is_finite() || !b.is_finite() || a >= b)
    {
        return Err("Размеры модели не позволяют разместить оснастку.".into());
    }
    for axis in 0..3 {
        let u = (axis + 1) % 3;
        let v = (axis + 2) % 3;
        for x in [lo[u], hi[u]] {
            for y in [lo[v], hi[v]] {
                let mut a = lo;
                a[u] = x;
                a[v] = y;
                let mut b = a;
                b[axis] = hi[axis];
                lines.extend([a, b]);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mill::{Command, Job};
    use crate::surfaces::{demo, recognize};
    use std::sync::Arc;

    #[test]
    fn plate_and_two_jaws_follow_the_entire_part_in_world_space() {
        let mut doc = demo();
        for p in &mut doc.meshes[0].vertices {
            p[0] += 100.;
            p[2] -= 7.;
        }
        let part = recognize(&doc.meshes).unwrap();
        let b = bounds(&part).unwrap();
        let a = Accessories {
            plate: true,
            jaws: true,
            clearance: 2.,
            ..Default::default()
        };
        let boxes = a.boxes(b).unwrap();
        assert_eq!(boxes.len(), 3);
        assert_eq!(boxes[0].0, "Плита");
        assert_eq!(boxes[1].0, "Передняя губка");
        assert_eq!(boxes[2].0, "Задняя губка");
        assert_eq!((boxes[1].1.min.y, boxes[2].1.max.y), (-47., 47.));
        assert!(Accessories::default().boxes(b).unwrap().is_empty());
        let lines = a.wires(b).unwrap();
        assert_eq!(lines.len(), 3 * 12 * 2);
        assert!(lines.contains(&[35., -50., -15.]));
        assert!(lines.contains(&[165., 50., -7.]));
        assert!(lines.contains(&[50., -47., -7.]));
        assert!(lines.contains(&[150., 37., -1.]));
        assert!(lines.as_chunks::<2>().0.iter().all(|[p, q]| p != q));
        assert!(Accessories::default().wires(b).unwrap().is_empty());
    }

    #[test]
    fn dimensions_rebuild_wires_and_failed_edits_keep_the_last_commit() {
        let part = Arc::new(recognize(&demo().meshes).unwrap());
        let mut job = Job::new(part.clone());
        let mut value = Accessories {
            plate: true,
            jaws: true,
            ..Default::default()
        };
        job.apply(Command::Accessories(value)).unwrap();
        let original = job.overlay.clone().unwrap();
        assert_eq!(job.fixture_dimensions(), Some([130., 100., 70.]));
        value.clearance = 3.;
        job.apply(Command::Accessories(value)).unwrap();
        let edited = job.overlay.clone().unwrap();
        assert_ne!(edited.fixture, original.fixture);
        assert_eq!(edited.fill, original.fill);
        assert_eq!(job.fixture_dimensions(), Some([130., 100., 76.]));
        let restored = Job::restore(part.clone(), job.setup).unwrap();
        assert_eq!(restored.overlay.unwrap().fixture, edited.fixture);
        value.clearance = f64::NAN;
        assert!(job.apply(Command::Accessories(value)).is_err());
        assert!(Arc::ptr_eq(&edited, job.overlay.as_ref().unwrap()));
        let mut bad = job.setup;
        bad.accessories = value;
        assert!(Job::restore(part, bad).is_err());
        job.apply(Command::Undo).unwrap();
        assert_eq!(job.overlay.unwrap().fixture, original.fixture);
    }

    #[test]
    fn reject_invalid_and_inconsistent_dimensions_even_from_a_project() {
        let a = Accessories {
            plate: true,
            jaws: true,
            ..Default::default()
        };
        let mut json = serde_json::to_value(a).unwrap();
        assert_eq!(
            serde_json::from_value::<Accessories>(json.clone()).unwrap(),
            a
        );
        json["verified"] = serde_json::json!(true);
        assert!(serde_json::from_value::<Accessories>(json).is_err());
        for bad in [
            Accessories { plate: false, ..a },
            Accessories { margin: 9., ..a },
            Accessories {
                jaw_height: 0.,
                ..a
            },
            Accessories {
                thickness: f64::NAN,
                ..a
            },
            Accessories {
                jaw_depth: f64::INFINITY,
                ..a
            },
            Accessories {
                clearance: -1.,
                ..a
            },
            Accessories { offset: 1., ..a },
            Accessories {
                plane: true,
                offset: f64::NAN,
                ..a
            },
        ] {
            assert!(bad.validate().is_err());
        }
    }
}
