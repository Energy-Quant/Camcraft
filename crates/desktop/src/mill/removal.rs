//! CamCraft +Z planar workbench; center-sampled dexel sweep per camcraft-sim::stock_sim and Van Hook (1986).
mod mesh;
mod nominal;
mod replay;
mod sampling;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod union;
mod validation;

pub(crate) use nominal::Deviation;
pub(crate) use sampling::Detail;

use super::{Blank, Job};
use crate::{post::Axes, tooling, types::Overlay};
use camcraft_cl::cl::Toolpath;
use camcraft_geometry::geometry::Point3;
use camcraft_sim::stock_sim::Dexel;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

const Z_TOL_MM: f64 = 1e-6;
const ROUNDTRIP_TOL_MM: f64 = 1e-6;
const MAX_AXIS_CELLS: usize = 641;
const MAX_CANDIDATE_CELLS: usize = 25_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Comparison {
    pub tolerance_mm: f64,
    pub coarse: Deviation,
    pub fine: Deviation,
    pub fine_pitch: f64,
    pub fine_removed_mm3: f64,
    pub shifted: Deviation,
    pub shifted_removed_mm3: f64,
    pub detail: Detail,
}

pub(crate) struct Frame {
    pub overlay: Arc<Overlay>,
    pub step: usize,
    pub total: usize,
    pub pitch: f64,
    pub removed_mm3: f64,
    pub remaining_mm3: f64,
    pub tip: Option<[f64; 3]>,
    pub seconds: f64,
    pub operation_mm3: f64,
    pub comparison: Option<Comparison>,
}

pub(crate) struct Request {
    blank: Blank,
    part: Arc<crate::surfaces::Part>,
    tolerance: Option<f64>,
    path: Option<Arc<Toolpath>>,
    radius: f64,
    step: usize,
    total: usize,
    safe_z: f64,
    ap: f64,
    predecessors: Vec<replay::Sweep>,
    cancel: Option<Arc<AtomicBool>>,
}

struct Prepared {
    dex: Dexel,
    pitch: f64,
    total: usize,
    tip: Option<[f64; 3]>,
    seconds: f64,
    volume_mm3: f64,
    prior_mm3: f64,
}

fn checked_radius(
    setup: super::Setup,
    motion: super::MotionStats,
    path: &Toolpath,
    blank: Blank,
) -> Result<f64, String> {
    if motion.moves != path.len() || path.is_empty() {
        return Err("Число ходов не согласуется с сохранённым маршрутом.".into());
    }
    let tool = tooling::tools()
        .get(setup.cut.tool)
        .filter(|tool| tool.flat)
        .ok_or("Для съёма нужна плоская концевая фреза из каталога.")?;
    let radius = tool.diameter / 2.;
    if !radius.is_finite() || radius <= 0. {
        return Err("Некорректный радиус фрезы.".into());
    }
    if !tool.flute.is_finite() || tool.flute < setup.cut.ap {
        return Err("Длина кромки фрезы меньше глубины ap.".into());
    }
    if !motion.safe_z.is_finite() || motion.safe_z <= blank.bounds.max.z {
        return Err("Безопасная высота должна быть строго выше заготовки.".into());
    }
    Ok(radius)
}

impl Request {
    pub(crate) fn new(job: &Job, step: usize) -> Result<Self, String> {
        let setup = job.setup;
        if setup.axes != Axes::Three {
            return Err("Съём материала доступен только для трёхосевого построения.".into());
        }
        if let Some(index) = job.plan().blocker() {
            return Err(format!(
                "Сначала постройте операцию {:03}.",
                (index + 1) * 10
            ));
        }
        let blank = job.blank()?;
        let mut predecessors = Vec::new();
        for (index, operation) in job
            .plan()
            .operations
            .iter()
            .take(job.plan().active)
            .enumerate()
        {
            let route = job
                .routes
                .get(index)
                .ok_or("Нет маршрута предыдущей операции.")?;
            let radius = checked_radius(operation.setup, route.motion, &route.path, blank)?;
            predecessors.push(replay::Sweep {
                path: route.path.clone(),
                radius,
                safe_z: route.motion.safe_z,
            });
        }
        if !setup.build {
            if job.path.is_some() || job.motion.is_some() {
                return Err("Несогласованное состояние: маршрут есть без построения.".into());
            }
            if step != 0 {
                return Err("Маршрут ещё не построен: доступен только исходный блок.".into());
            }
            return Ok(Self {
                blank,
                part: job.part.clone(),
                tolerance: None,
                path: None,
                radius: 0.,
                step,
                total: 0,
                safe_z: blank.bounds.max.z,
                ap: setup.cut.ap,
                predecessors,
                cancel: None,
            });
        }
        let path = job
            .path
            .clone()
            .ok_or("Построение отмечено, но маршрут отсутствует.")?;
        let motion = job
            .motion
            .ok_or("Построение отмечено, но нет проверенных статистических данных.")?;
        if step > motion.moves {
            return Err(format!(
                "Шаг {step} вне маршрута: доступно ходов {}.",
                motion.moves
            ));
        }
        let radius = checked_radius(setup, motion, &path, blank)?;
        Ok(Self {
            blank,
            part: job.part.clone(),
            tolerance: None,
            path: Some(path),
            radius,
            step,
            total: motion.moves,
            safe_z: motion.safe_z,
            ap: setup.cut.ap,
            predecessors,
            cancel: None,
        })
    }

    pub(crate) fn with_cancel(mut self, cancel: Arc<AtomicBool>) -> Self {
        self.cancel = Some(cancel);
        self
    }

    fn check_cancelled(&self) -> Result<(), String> {
        if self
            .cancel
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            return Err("Расчёт остатка отменён.".into());
        }
        Ok(())
    }

    pub(crate) fn with_comparison(mut self, tolerance: Option<f64>) -> Self {
        self.tolerance = tolerance;
        self
    }

    pub(crate) fn compute(self) -> Result<Frame, String> {
        let prepared = self.prepare()?;
        self.check_cancelled()?;
        let (map, comparison) = if let Some(tol) = self.tolerance {
            let map = nominal::compare(&self.part, self.blank, &prepared.dex, tol)?;
            let repeat = |pitch, phase| {
                let replay = self.replay_at(pitch, phase, false)?;
                let result = nominal::compare(&self.part, self.blank, &replay.dex, tol)?;
                Ok::<_, String>((result.stats, result.removed_mm3))
            };
            let fine_pitch = prepared.pitch * 0.5;
            let (fine, fine_removed_mm3) = repeat(fine_pitch, Phase::Centered)
                .map_err(|error| format!("Не удалось уточнить сетку: {error}"))?;
            let (shifted, shifted_removed_mm3) = repeat(prepared.pitch, Phase::Shifted)
                .map_err(|error| format!("Не удалось сдвинуть сетку: {error}"))?;
            let comparison = Comparison {
                tolerance_mm: tol,
                coarse: map.stats,
                fine,
                fine_pitch,
                fine_removed_mm3,
                shifted,
                shifted_removed_mm3,
                detail: sampling::inspect(&self.part, prepared.pitch),
            };
            (Some(map), Some(comparison))
        } else {
            (None, None)
        };
        self.check_cancelled()?;
        let (overlay, removed_mm3) = mesh::build(
            self.blank,
            &prepared.dex,
            map.as_ref().map(|m| m.bands.as_slice()),
        )?;
        if !removed_mm3.is_finite()
            || removed_mm3 < -1e-6
            || removed_mm3 > prepared.volume_mm3 + 1e-6
        {
            return Err("Расчёт съёма дал недопустимый объём.".into());
        }
        let operation_mm3 = removed_mm3 - prepared.prior_mm3;
        if !operation_mm3.is_finite() || operation_mm3 < -1e-6 {
            return Err("Съём активной операции вышел за пределы предыдущего остатка.".into());
        }
        let operation_mm3 = if operation_mm3.abs() < 1e-8 {
            0.
        } else {
            operation_mm3.max(0.)
        };
        let remaining_mm3 = prepared.volume_mm3 - removed_mm3;
        if !remaining_mm3.is_finite() || remaining_mm3 < -1e-6 {
            return Err("Остаток заготовки стал отрицательным или неконечным.".into());
        }
        Ok(Frame {
            overlay,
            step: self.step,
            total: prepared.total,
            pitch: prepared.pitch,
            removed_mm3: removed_mm3.max(0.),
            remaining_mm3: remaining_mm3.max(0.),
            tip: prepared.tip,
            seconds: prepared.seconds,
            operation_mm3,
            comparison,
        })
    }

    fn prepare(&self) -> Result<Prepared, String> {
        let [dx, dy, _] = self.blank.size();
        self.prepare_at((dx.max(dy) / 320.).max(0.001), Phase::Centered)
    }

    fn prepare_at(&self, pitch: f64, phase: Phase) -> Result<Prepared, String> {
        self.replay_at(pitch, phase, matches!(phase, Phase::Centered))
    }

    fn replay_at(&self, pitch: f64, phase: Phase, measure_input: bool) -> Result<Prepared, String> {
        self.check_cancelled()?;
        let [dx, dy, dz] = self.blank.size();
        if ![dx, dy, dz].into_iter().all(|v| v.is_finite() && v > 0.) {
            return Err("Заготовка должна иметь конечные положительные размеры.".into());
        }
        let volume_mm3 = dx * dy * dz;
        if !volume_mm3.is_finite() || volume_mm3 <= 0. {
            return Err("Объём заготовки вне допустимого диапазона.".into());
        }
        let smallest = self
            .predecessors
            .iter()
            .map(|prior| prior.radius)
            .chain(self.path.as_ref().map(|_| self.radius))
            .reduce(f64::min);
        let built = self.path.is_some() || !self.predecessors.is_empty();
        let mut dex = grid(self.blank, smallest.unwrap_or(0.), built, pitch, phase)?;
        let floor_z = -dz;
        let nominal_z = -self.ap;
        let mut spent = 0usize;
        for (index, prior) in self.predecessors.iter().enumerate() {
            self.sweep(
                &mut dex,
                &prior.path,
                prior.safe_z,
                prior.radius,
                prior.path.len(),
                &mut spent,
            )
            .map_err(|error| format!("Операция {:03}: {error}", (index + 1) * 10))?;
        }
        let prior_mm3 = if self.predecessors.is_empty() || !measure_input {
            0.
        } else {
            mesh::removed(self.blank, &dex)?
        };
        let mut seconds = 0.;
        let mut tip = None;
        if let Some(path) = &self.path {
            seconds = self.sweep(
                &mut dex,
                path,
                self.safe_z,
                self.radius,
                self.step,
                &mut spent,
            )?;
            if let Some(movement) = self.step.checked_sub(1).and_then(|i| path.moves.get(i)) {
                let local = self.blank.local(movement.to);
                let roundtrip = self.blank.model(local);
                if [
                    roundtrip.x - movement.to.x,
                    roundtrip.y - movement.to.y,
                    roundtrip.z - movement.to.z,
                ]
                .into_iter()
                .any(|d| !d.is_finite() || d.abs() > ROUNDTRIP_TOL_MM)
                {
                    return Err("Преобразование координат заготовки необратимо.".into());
                }
                tip = Some([local.x, local.y, local.z]);
            }
        }
        self.check_cancelled()?;
        for cell in 0..dex.cells() {
            let top = dex.top_at(cell);
            if !top.is_finite()
                || top > Z_TOL_MM
                || top < floor_z - Z_TOL_MM
                || top < nominal_z - 2. * Z_TOL_MM
            {
                return Err(
                    "Высота остатка вышла за пределы заготовки или плоскости прохода.".into(),
                );
            }
        }
        Ok(Prepared {
            dex,
            pitch,
            total: self.total,
            tip,
            seconds,
            volume_mm3,
            prior_mm3,
        })
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Centered,
    Shifted,
}

fn grid(blank: Blank, radius: f64, built: bool, pitch: f64, phase: Phase) -> Result<Dexel, String> {
    let [dx, dy, _] = blank.size();
    if !pitch.is_finite() || pitch <= 0. {
        return Err("Шаг сетки съёма должен быть конечным и положительным.".into());
    }
    if built && (dx < pitch || dy < pitch) {
        return Err("Слишком вытянутая заготовка для сетки съёма.".into());
    }
    if built && pitch > radius / 3. {
        return Err(format!(
            "Сетка {pitch:.3} мм грубее трети радиуса фрезы. Уменьшите габарит заготовки."
        ));
    }
    // Only the lattice moves. The blank, nominal and CL stay in block coordinates.
    let start = match phase {
        Phase::Centered => 0.,
        Phase::Shifted => -0.5 * pitch,
    };
    let dex = Dexel::block(start, start, dx, dy, 0., pitch).map_err(|e| e.to_string())?;
    if dex.nx > MAX_AXIS_CELLS || dex.ny > MAX_AXIS_CELLS {
        return Err(format!(
            "Сетка съёма {}×{} превышает {MAX_AXIS_CELLS} ячеек по оси.",
            dex.nx, dex.ny
        ));
    }
    Ok(dex)
}

fn block_point(blank: Blank, p: Point3) -> Point3 {
    Point3::new(
        p.x - blank.bounds.min.x,
        p.y - blank.bounds.min.y,
        p.z - blank.bounds.max.z,
    )
}
