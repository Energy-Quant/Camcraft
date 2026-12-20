//! Ordered union replay of planar cutter sweeps for CamCraft workbench B3/F1.2.
use super::{MAX_CANDIDATE_CELLS, Request, block_point, validation};
use camcraft_cl::cl::{MoveKind, Toolpath};
use camcraft_sim::stock_sim::Dexel;
use std::sync::Arc;

pub(super) struct Sweep {
    pub(super) path: Arc<Toolpath>,
    pub(super) radius: f64,
    pub(super) safe_z: f64,
}

impl Request {
    pub(super) fn sweep(
        &self,
        dex: &mut Dexel,
        path: &Toolpath,
        safe_z: f64,
        radius: f64,
        step: usize,
        spent: &mut usize,
    ) -> Result<f64, String> {
        validation::validate_path(path, safe_z, self.blank.bounds.max.z - self.ap)?;
        let pitch = dex.cell;
        let mut seconds = 0.;
        for (index, movement) in path.moves.iter().take(step).enumerate() {
            if index % 256 == 0 {
                self.check_cancelled()?;
            }
            if movement.kind == MoveKind::Rapid {
                continue;
            }
            debit(movement, radius, pitch, dex.nx, dex.ny, spent)?;
            let mut a = block_point(self.blank, movement.from);
            let b = block_point(self.blank, movement.to);
            if movement.kind == MoveKind::Plunge {
                // A vertical sweep ends at the actual CL Z.
                a.z = b.z;
            }
            dex.cut_chord(a, b, radius);
            let feed = movement
                .feed
                .ok_or("Рабочий ход без положительной подачи.")?;
            let length = (movement.to.x - movement.from.x)
                .hypot(movement.to.y - movement.from.y)
                .hypot(movement.to.z - movement.from.z);
            seconds += 60. * length / feed;
        }
        if !seconds.is_finite() || seconds < 0. {
            return Err("Время рабочих движений вне допустимого диапазона.".into());
        }
        Ok(seconds)
    }
}

fn debit(
    movement: &camcraft_cl::cl::Move,
    radius: f64,
    pitch: f64,
    nx: usize,
    ny: usize,
    spent: &mut usize,
) -> Result<(), String> {
    let reach = 2. * radius / pitch + 3.;
    let x = ((movement.to.x - movement.from.x).abs() / pitch + reach)
        .ceil()
        .min(nx as f64);
    let y = ((movement.to.y - movement.from.y).abs() / pitch + reach)
        .ceil()
        .min(ny as f64);
    if !x.is_finite() || !y.is_finite() || x < 0. || y < 0. {
        return Err("Не удалось оценить число ячеек съёма.".into());
    }
    let cells = (x as usize).saturating_mul(y as usize);
    *spent = spent.saturating_add(cells);
    if *spent > MAX_CANDIDATE_CELLS {
        return Err(format!(
            "Слишком много ячеек съёма: более {MAX_CANDIDATE_CELLS}. Уменьшите число проходов или выберите более ранний ход."
        ));
    }
    Ok(())
}
