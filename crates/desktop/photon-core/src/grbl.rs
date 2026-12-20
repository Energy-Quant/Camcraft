//! Постпроцессор GRBL 1.1 (лазерный режим).
//!
//! Допущения профиля: `$32=1` (laser mode), `$30` равен `s_max` документа —
//! это проверяет оператор, программа ничего не знает о станке. Только
//! ASCII-числовой G-код: никаких пользовательских строк и комментариев.
//! Здесь же выполняется перевод единиц: мм/с -> мм/мин (F) и проценты ->
//! шкала мощности контроллера (S). Без возврата в ноль, без G92, без M2.
//!
//! Координаты квантуются в целые микроны (0.001 мм) до сравнения и вывода:
//! дубли точек пропускаются, а вырождение и выход за границу стола
//! после округления отменяют весь экспорт.

use crate::model::*;

fn fmt(v: f64) -> String {
    let s = format!("{:.3}", v);
    let t = s.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() || t == "-" {
        "0".to_string()
    } else {
        t.to_string()
    }
}

/// Микронное квантование с проверкой конечности и разумных границ.
fn microns(v: f64) -> Result<i64> {
    if !v.is_finite() {
        return Err(Error::NonFinite("координата штриха"));
    }
    let q = (v * 1000.0).round();
    if q.abs() > 1e15 {
        return Err(Error::OutOfRange("координата штриха"));
    }
    Ok(q as i64)
}

fn fmt_um(q: i64) -> String {
    fmt(q as f64 / 1000.0)
}

pub(crate) struct GrblMode {
    feed: f64,
    power: f64,
}

/// Общая проверка и квантование штриха. Буфер переиспользуется для всего плана.
pub(crate) fn prepare_stroke(
    doc: &Document,
    st: &Stroke,
    qpts: &mut Vec<(i64, i64)>,
) -> Result<Option<GrblMode>> {
    let eps = 1e-6;
    // валидация до любых пропусков: битый штрих нельзя молча пропустить
    if !st.speed_mm_s.is_finite() || !st.power_pct.is_finite() {
        return Err(Error::NonFinite("скорость/мощность штриха"));
    }
    if st.power_pct < 0.0 || st.power_pct > 100.0 {
        return Err(Error::OutOfRange("мощность штриха 0..100 %"));
    }
    if st.power_pct == 0.0 || st.points.len() < 2 {
        return Ok(None); // нулевая мощность — холостой пропуск по контракту плана
    }
    if st.speed_mm_s <= 0.0 || st.speed_mm_s > 1000.0 {
        return Err(Error::OutOfRange("скорость штриха 0..1000 мм/с"));
    }
    for p in &st.points {
        if !p[0].is_finite() || !p[1].is_finite() {
            return Err(Error::NonFinite("координата штриха"));
        }
        if p[0] < -eps || p[1] < -eps || p[0] > doc.bed_mm[0] + eps || p[1] > doc.bed_mm[1] + eps {
            return Err(Error::OutOfBed(format!(
                "точка штриха ({:.3}, {:.3}) вне стола {}×{} мм",
                p[0], p[1], doc.bed_mm[0], doc.bed_mm[1]
            )));
        }
    }
    let s_val = (doc.s_max as f64 * st.power_pct / 100.0).round();
    if s_val < 1.0 {
        return Err(Error::OutOfRange(
            "мощность ниже разрешения профиля $30: на заданной шкале s_max округляется до S0",
        ));
    }
    let feed = st.speed_mm_s * 60.0;
    if (feed * 1000.0).round() < 1.0 {
        return Err(Error::OutOfRange(
            "подача округляется до F0 на сетке 0.001 мм/мин: скорость слишком мала",
        ));
    }
    // квантуем точки в микроны; точные (поплавковые) дубли сшиваются,
    // а различные точки, схлопнувшиеся в одну координату сетки, — ошибка
    qpts.clear();
    qpts.reserve(st.points.len());
    let mut prior: Option<[f64; 2]> = None;
    for p in &st.points {
        let q = (microns(p[0])?, microns(p[1])?);
        let [x, y] = [q.0, q.1].map(|v| v as f64 / 1000.0);
        if x < 0.0 || y < 0.0 || x > doc.bed_mm[0] || y > doc.bed_mm[1] {
            return Err(Error::OutOfBed(format!(
                "округление GRBL до микрометра вывело точку ({x:.3}, {y:.3}) за границу стола"
            )));
        }
        if qpts.last() == Some(&q) {
            if prior.is_some_and(|last: [f64; 2]| {
                (p[0] - last[0]).abs().max((p[1] - last[1]).abs()) > 1e-10
            }) {
                return Err(Error::Degenerate(format!(
                    "различные точки штриха операции {} квантуются в одну координату сетки 0.001 мм — геометрия ниже разрешения экспорта",
                    st.operation_id
                )));
            }
            continue;
        }
        prior = Some(*p);
        qpts.push(q);
    }
    if qpts.len() < 2 {
        return Err(Error::Degenerate(format!(
            "штрих операции {} схлопывается в точку при квантовании 0.001 мм — геометрия ниже разрешения экспорта",
            st.operation_id
        )));
    }
    Ok(Some(GrblMode { feed, power: s_val }))
}

/// Генерация G-кода из плана штрихов. Порядок — порядок плана.
/// Перед каждым рабочим ходом: M5, ускоренный подвод G0, M4 S0,
/// затем рабочие строки G1 с F и S. Программа завершается M5.
pub fn grbl(doc: &Document, strokes: &[Stroke]) -> Result<String> {
    validate(doc)?;
    let mut out = String::with_capacity(strokes.len() * 64 + 64);
    out.push_str("M5\nG21\nG90\nG94\nG54\n");
    let mut qpts = Vec::new();
    for st in strokes {
        let Some(GrblMode { feed, power }) = prepare_stroke(doc, st, &mut qpts)? else {
            continue;
        };
        out.push_str("M5\n");
        let (x0, y0) = qpts[0];
        out.push_str(&format!("G0 X{} Y{}\n", fmt_um(x0), fmt_um(y0)));
        out.push_str("M4 S0\n");
        let mut feed_written = false;
        for &(x, y) in &qpts[1..] {
            if feed_written {
                out.push_str(&format!("G1 X{} Y{}\n", fmt_um(x), fmt_um(y)));
            } else {
                out.push_str(&format!(
                    "G1 X{} Y{} F{} S{}\n",
                    fmt_um(x),
                    fmt_um(y),
                    fmt(feed),
                    fmt(power)
                ));
                feed_written = true;
            }
        }
        out.push_str("M5\n");
    }
    if !out.ends_with("M5\n") {
        out.push_str("M5\n");
    }
    debug_assert!(out.is_ascii());
    debug_assert!(out.ends_with("M5\n"));
    Ok(out)
}
