//! Exact +Z cutter-location program validation for the CamCraft planar removal preview.
use super::Z_TOL_MM;
use camcraft_cl::cl::{Move, MoveKind, Toolpath};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= Z_TOL_MM
}

fn plain_move(movement: &Move, index: usize) -> Result<(), String> {
    if movement.arc.is_some() || movement.axis.is_some() || movement.rotary.is_some() {
        return Err(format!(
            "Ход {index}: дуги, наклон инструмента и поворотные оси не поддерживаются."
        ));
    }
    Ok(())
}

fn cutting_feed(movement: &Move, index: usize) -> Result<(), String> {
    if !movement.feed.is_some_and(|f| f.is_finite() && f > 0.) {
        return Err(format!("Ход {index}: нужна конечная положительная подача."));
    }
    Ok(())
}

pub(super) fn validate_path(path: &Toolpath, safe_z: f64, nominal_z: f64) -> Result<(), String> {
    if path.is_empty() || !path.is_chained() || !path.all_finite() {
        return Err("Маршрут пуст, разорван или содержит недопустимые координаты.".into());
    }
    if !path.cycles.is_empty()
        || !path.notes.is_empty()
        || !path.comps.is_empty()
        || !path.threads.is_empty()
        || !path.probes.is_empty()
        || !path.breaks.is_empty()
        || path.plasma.is_some()
        || path.skipped != 0
    {
        return Err("Маршрут содержит элементы вне плоского построения +Z.".into());
    }
    let moves = &path.moves;
    let mut i = 0;
    while i < moves.len() {
        let number = i + 1;
        let plunge = &moves[i];
        plain_move(plunge, number)?;
        cutting_feed(plunge, number)?;
        if plunge.kind != MoveKind::Plunge
            || plunge.from.x != plunge.to.x
            || plunge.from.y != plunge.to.y
            || !close(plunge.from.z, safe_z)
            || !close(plunge.to.z, nominal_z)
        {
            return Err(format!(
                "Ход {number}: ожидалось вертикальное врезание от безопасной высоты до плоскости."
            ));
        }
        i += 1;
        let number = i + 1;
        let feed = moves
            .get(i)
            .ok_or_else(|| format!("Ход {number}: после врезания нет рабочего хода."))?;
        plain_move(feed, number)?;
        cutting_feed(feed, number)?;
        let horizontal = (feed.to.x - feed.from.x).hypot(feed.to.y - feed.from.y);
        if feed.kind != MoveKind::Feed
            || horizontal <= 0.
            || !close(feed.from.z, nominal_z)
            || !close(feed.to.z, nominal_z)
        {
            return Err(format!(
                "Ход {number}: ожидался ненулевой горизонтальный рабочий ход в плоскости."
            ));
        }
        i += 1;
        let number = i + 1;
        let retract = moves
            .get(i)
            .ok_or_else(|| format!("Ход {number}: после рабочего хода нет отвода."))?;
        plain_move(retract, number)?;
        if retract.kind != MoveKind::Rapid
            || retract.feed.is_some()
            || retract.from.x != retract.to.x
            || retract.from.y != retract.to.y
            || !close(retract.from.z, nominal_z)
            || !close(retract.to.z, safe_z)
        {
            return Err(format!(
                "Ход {number}: ожидался вертикальный отвод на безопасную высоту."
            ));
        }
        i += 1;
        if i < moves.len() && moves[i].kind == MoveKind::Rapid {
            let number = i + 1;
            let traverse = &moves[i];
            plain_move(traverse, number)?;
            let horizontal =
                (traverse.to.x - traverse.from.x).hypot(traverse.to.y - traverse.from.y);
            if traverse.feed.is_some()
                || horizontal <= 0.
                || !close(traverse.from.z, safe_z)
                || !close(traverse.to.z, safe_z)
            {
                return Err(format!(
                    "Ход {number}: переход допустим только горизонтально на безопасной высоте."
                ));
            }
            i += 1;
            if i == moves.len() {
                return Err(format!(
                    "Ход {number}: переход без следующего врезания не создаётся построением."
                ));
            }
        }
        if i < moves.len() && moves[i].kind != MoveKind::Plunge {
            return Err(format!(
                "Ход {}: после отвода ожидалось следующее врезание.",
                i + 1
            ));
        }
    }
    let end = moves.last().map(|m| m.to).ok_or("Маршрут пуст.")?;
    if !close(end.z, safe_z) {
        return Err("Маршрут не завершается отводом на безопасную высоту.".into());
    }
    Ok(())
}
