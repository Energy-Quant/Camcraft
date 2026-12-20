//! Draft overlays use the recognized geometry and the catalog's display meshes.
use super::{Accessories, MotionStats, Setup, accessories};
use crate::{
    surfaces::Part,
    tooling::{self, Cut, Rates},
    types::{Document, Node, Overlay},
};
use camcraft_geometry::geometry::Aabb;
use glam::{DVec3, Vec3};
use std::sync::{Arc, OnceLock};

#[derive(Default)]
pub(super) struct Preview {
    pub(super) overlay: Option<Overlay>,
    pub(super) datum: Option<Datum>,
    pub(super) length_mm: f64,
    pub(super) segments: usize,
    pub(super) seconds: f64,
    pub(super) motion: Option<MotionStats>,
    pub(super) path: Option<Arc<camcraft_cl::cl::Toolpath>>,
}

impl Preview {
    pub(super) fn new(part: &Part, face: Option<usize>) -> Self {
        let Some((index, face)) = face.and_then(|i| part.faces.get(i).map(|f| (i, f))) else {
            return Self::default();
        };
        let fill = part.highlight(index);
        Self {
            datum: Datum::from_face(&fill, face.normal),
            overlay: Some(Overlay {
                fill,
                edges: part.outline(index),
                ..Overlay::default()
            }),
            ..Self::default()
        }
    }

    pub(super) fn decorate(
        &mut self,
        part: &Part,
        setup: Setup,
        bounds: &OnceLock<Option<Aabb>>,
    ) -> Result<(), String> {
        let value = setup.accessories;
        if value != value.without_datums() {
            let overlay = self
                .overlay
                .as_mut()
                .ok_or("Для построения выберите грань.")?;
            if value.outline {
                if overlay.edges.is_empty() {
                    return Err("Для этой грани нет распознанной границы.".into());
                }
                overlay.construction.extend_from_slice(&overlay.edges);
            }
            if value.point || value.axis || value.plane {
                let datum = self
                    .datum
                    .ok_or("Не подтверждена плоскость выбранной грани.")?;
                datum.draw(value, &mut overlay.construction)?;
            }
        }
        if value.plate {
            let bounds = bounds
                .get_or_init(|| accessories::bounds(part))
                .ok_or("Не определены габариты детали для оснастки.")?;
            let lines = value.wires(setup.fixture_bounds(bounds)?)?;
            self.overlay.get_or_insert_with(Overlay::default).fixture = lines;
        }
        Ok(())
    }

    pub(super) fn build(
        &mut self,
        part: &Part,
        setup: Setup,
        rates: &Rates,
        bounds: Aabb,
    ) -> Result<(), String> {
        if let Some(reason) = setup.pass_restriction() {
            return Err(reason.into());
        }
        if let Some(body) = part.open_body {
            return Err(format!(
                "Тело {}: оболочка открыта или имеет несогласованные швы. Исправьте сетку и откройте модель снова.",
                body + 1
            ));
        }
        if setup.face.is_none() && !part.faces.iter().any(|face| face.eligible) {
            return Err(
                "Нет подходящей верхней грани +Z. Проверьте ориентацию модели и замкнутость тел."
                    .into(),
            );
        }
        let index = setup.face.ok_or("Выберите грань для построения проходов")?;
        let face = part.faces.get(index).ok_or("Выбранная грань отсутствует")?;
        if !face.eligible {
            return Err(format!("Построение проходов недоступно. {}", face.reason));
        }
        let tool = tooling::tools()
            .get(setup.cut.tool)
            .ok_or("Выбранный инструмент отсутствует в каталоге")?;
        if !tool.flat {
            return Err("Для построения проходов нужна плоская концевая фреза".into());
        }

        let passes = setup
            .strategy
            .passes(part, index, tool.diameter, setup.cut.ae)?;
        if !rates.feed.is_finite() || rates.feed <= 0.0 {
            return Err("Недопустимая рабочая подача".into());
        }
        if !rates.plunge.is_finite() || rates.plunge <= 0.0 {
            return Err("Недопустимая подача врезания".into());
        }
        let seconds = passes.length_mm / rates.feed * 60.0;
        if passes.segments.is_empty()
            || !passes.length_mm.is_finite()
            || passes.length_mm <= 0.0
            || !seconds.is_finite()
            || seconds <= 0.0
        {
            return Err("Не удалось получить конечную длину и время проходов".into());
        }

        let overlay = self.overlay.as_mut().ok_or("Отсутствует подсветка грани")?;
        overlay.cuts = passes.segments.iter().flatten().copied().collect();
        let (stats, path) = super::motion::plan(&passes, setup, rates, bounds, overlay)?;
        self.motion = Some(stats);
        self.path = Some(Arc::new(path));
        self.length_mm = passes.length_mm;
        self.segments = passes.segments.len();
        self.seconds = seconds;
        Ok(())
    }
}

/// A geometric reference, never a cutting position: the area centroid may be in a hole.
#[derive(Clone, Copy)]
pub struct Datum {
    pub center: DVec3,
    pub normal: DVec3,
    u: DVec3,
    v: DVec3,
    lo: DVec3,
    hi: DVec3,
}

impl Datum {
    fn from_face(fill: &[[f32; 3]], normal: [f64; 3]) -> Option<Self> {
        let n = DVec3::from_array(normal).try_normalize()?;
        let helper = if n.z.abs() < 0.9 { DVec3::Z } else { DVec3::Y };
        let u = helper.cross(n).try_normalize()?;
        let v = n.cross(u);
        let point = |p| Vec3::from_array(p).as_dvec3();
        let mut moment = DVec3::ZERO;
        let mut weight = 0.;
        let (triangles, tail) = fill.as_chunks::<3>();
        for &triangle in triangles {
            let [a, b, c] = triangle.map(point);
            let twice_area = (b - a).cross(c - a).length();
            moment += (a + b + c) * twice_area;
            weight += twice_area;
        }
        if !tail.is_empty() || weight <= 0. || !weight.is_finite() {
            return None;
        }
        let center = moment / (3. * weight);
        if !center.is_finite() {
            return None;
        }
        // Check the original facets, not just the lattice normal: recognition can
        // join nearly flat regions. Do not give a warped patch a fictitious plane.
        let mut lo = DVec3::splat(f64::INFINITY);
        let mut hi = DVec3::splat(f64::NEG_INFINITY);
        for &p in fill {
            let d = point(p) - center;
            let local = DVec3::new(d.dot(u), d.dot(v), d.dot(n));
            if !local.is_finite() || local.z.abs() > 2. / camcraft_geometry::geo2d::SCALE {
                return None;
            }
            lo = lo.min(local);
            hi = hi.max(local);
        }
        (hi.x > lo.x && hi.y > lo.y).then_some(Self {
            center,
            normal: n,
            u,
            v,
            lo,
            hi,
        })
    }

    fn draw(self, value: Accessories, lines: &mut Vec<[f32; 3]>) -> Result<(), String> {
        let mut line = |a: DVec3, b: DVec3| -> Result<(), String> {
            let (a, b) = (a.as_vec3(), b.as_vec3());
            if !a.is_finite() || !b.is_finite() || a == b {
                return Err("Построение меньше точности координат сцены.".into());
            }
            lines.extend([a.to_array(), b.to_array()]);
            Ok(())
        };
        let span = (self.hi - self.lo).max_element();
        let c = self.center;
        let (u, v) = (self.u, self.v);
        if value.point {
            for d in [u, v, self.normal] {
                line(c - d * span * 0.045, c + d * span * 0.045)?;
            }
        }
        if value.axis {
            let axis = self.normal * span * 0.4;
            line(c - axis, c + axis)?;
            // Both ends are equivalent: the canonical normal has no outward sign.
            for end in [c - axis, c + axis] {
                for (p, q) in [(u, v), (v, -u), (-u, -v), (-v, u)] {
                    line(end + p * span * 0.025, end + q * span * 0.025)?;
                }
            }
        }
        if value.plane {
            let origin = c + self.normal * value.offset;
            let margin = span * 0.07;
            let (x0, x1) = (self.lo.x - margin, self.hi.x + margin);
            let (y0, y1) = (self.lo.y - margin, self.hi.y + margin);
            let at = |x: f64, y: f64| origin + u * x + v * y;
            for t in [0., 1. / 3., 2. / 3., 1.] {
                let x = x0 + t * (x1 - x0);
                let y = y0 + t * (y1 - y0);
                line(at(x, y0), at(x, y1))?;
                line(at(x0, y), at(x1, y))?;
            }
        }
        Ok(())
    }
}

pub(super) fn assembly(cut: Cut) -> Result<Arc<Overlay>, String> {
    let meshes = tooling::assembly(cut)?;
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for mesh in &meshes {
        if mesh.node != Node::Model || mesh.vertices.is_empty() || mesh.vertices.len() % 3 != 0 {
            return Err("Некорректная геометрия сборки инструмента".into());
        }
        for vertex in &mesh.vertices {
            let point = Vec3::from_array(*vertex);
            if !point.is_finite() {
                return Err("Сборка инструмента содержит неконечные координаты".into());
            }
            lo = lo.min(point);
            hi = hi.max(point);
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        return Err("Сборка инструмента не содержит геометрии".into());
    }
    let center = lo * 0.5 + hi * 0.5;
    let radius = meshes
        .iter()
        .flat_map(|mesh| &mesh.vertices)
        .map(|vertex| (Vec3::from_array(*vertex) - center).length())
        .fold(0.0_f32, f32::max);
    if !radius.is_finite() || radius <= 0.0 {
        return Err("Недопустимые границы сборки инструмента".into());
    }

    Ok(Arc::new(Overlay {
        isolated: Some(Document {
            name: "Сборка инструмента".into(),
            history: None,
            meshes,
            center,
            radius,
            has_machine: false,
            notes: vec!["Сборка для осмотра. Столкновения со станком не проверялись.".into()],
        }),
        ..Overlay::default()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mill::{Command, Job},
        surfaces::{demo, recognize},
    };

    fn draft() -> Job {
        Job::new(Arc::new(recognize(&demo().meshes).unwrap()))
    }

    #[test]
    fn center_in_the_window_and_offset_plane_do_not_become_passes() {
        let mut job = draft();
        job.apply(Command::Build).unwrap();
        let cuts = job.overlay.as_ref().unwrap().cuts.clone();
        let stats = job.motion.unwrap();
        let datum = job.datum.unwrap();
        assert!(datum.center.distance(DVec3::new(0., 0., 12.)) < 1e-8);
        let value = Accessories {
            point: true,
            plane: true,
            offset: 2.,
            ..Default::default()
        };
        job.apply(Command::Accessories(value)).unwrap();
        let overlay = job.overlay.as_ref().unwrap();
        assert_eq!(overlay.cuts, cuts);
        assert_eq!(job.motion, Some(stats));
        assert_eq!(overlay.construction.len(), 6 + 16);
        assert!(overlay.construction[6..].iter().all(|p| p[2] == 14.));
        assert!(overlay.fixture.is_empty());
        assert!(
            Job::restore(
                job.part.clone(),
                Setup {
                    face: None,
                    build: false,
                    ..job.setup
                }
            )
            .is_err()
        );
    }

    #[test]
    fn a_new_face_clears_only_the_old_references_and_undo_recreates_them() {
        let mut job = draft();
        let value = Accessories {
            plate: true,
            outline: true,
            axis: true,
            ..Default::default()
        };
        job.show_assembly(true).unwrap();
        job.apply(Command::Accessories(value)).unwrap();
        assert!(!job.assembly_visible());
        let before = job.overlay.clone().unwrap();
        assert!(before.construction.starts_with(&before.edges));
        assert_eq!(before.construction.len(), before.edges.len() + 18);
        job.apply(Command::Select(None)).unwrap();
        assert_eq!(job.setup.accessories, value.without_datums());
        let plate = job.overlay.as_ref().unwrap();
        assert!(plate.fill.is_empty() && plate.construction.is_empty());
        assert_eq!(plate.fixture, before.fixture);
        assert!(job.apply(Command::Accessories(value)).is_err());
        job.apply(Command::Undo).unwrap();
        assert_eq!(
            job.overlay.as_ref().unwrap().construction,
            before.construction
        );
        let wall = job
            .part
            .faces
            .iter()
            .position(|f| f.normal[2] == 0.)
            .unwrap();
        job.apply(Command::Select(Some(wall))).unwrap();
        assert!(job.overlay.as_ref().unwrap().construction.is_empty());
        let reference = job.datum.unwrap();
        assert_eq!(reference.normal.z, 0.);
        job.apply(Command::Accessories(Accessories {
            plane: true,
            ..value
        }))
        .unwrap();
        for &v in job
            .overlay
            .as_ref()
            .unwrap()
            .construction
            .iter()
            .rev()
            .take(16)
        {
            let delta = Vec3::from_array(v).as_dvec3() - reference.center;
            assert!(delta.dot(reference.normal).abs() < 1e-6);
        }
    }
}
