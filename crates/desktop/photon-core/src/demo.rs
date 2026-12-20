//! Демонстрационные документы: доступны всегда, без зависимости от
//! конкретного интерфейса (Qt/legacy/тесты).

use crate::model::*;

/// Демонстрационный документ: калибровочный купон — контур реза,
/// штрихованная метка и гравировка эллипса. Полностью редактируемый.
pub fn demo_document() -> Document {
    // стол 165×110, купон 125×76 по центру, матрица 4×3 образцов внутри,
    // гравировки и штриховка раньше наружного реза (рез — последним:
    // вырезанный контур может сдвинуться)
    let mut doc = Document::new("Демо — калибровочный купон");
    doc.bed_mm = [165.0, 110.0];
    let cx = (165.0 - 125.0) / 2.0; // 20
    let cy = (110.0 - 76.0) / 2.0; // 17
    let mut id = 1u64;
    let mut next = move || {
        let v = id;
        id += 1;
        v
    };
    // матрица испытаний 4 колонки мощности × 3 строки скорости, ячейка 7 мм
    let cell = 7.0;
    let gap = 2.5;
    let pitch = cell + gap;
    let mx = cx + 8.0;
    let my = cy + 8.0;
    let speeds = [10.0, 20.0, 30.0];
    let powers = [20.0, 40.0, 60.0, 80.0];
    for (row, speed) in speeds.iter().enumerate() {
        for (col, power) in powers.iter().enumerate() {
            let oid = next();
            let opid = next();
            doc.objects.push(Object {
                id: oid,
                name: format!(
                    "Образец c{}r{} · {} мм/с · {}%",
                    col + 1,
                    row + 1,
                    speed,
                    power
                ),
                origin: [mx + col as f64 * pitch, my + row as f64 * pitch],
                size: [cell, cell],
                shape: Shape::Rect,
            });
            doc.operations.push(Operation {
                id: opid,
                object_id: oid,
                mode: Mode::Engrave,
                speed_mm_s: *speed,
                power_pct: *power,
                passes: 1,
                spacing_mm: 0.3,
                angle_deg: 0.0,
                enabled: true,
                preset_provenance: None,
            });
        }
    }
    // штрихованная метка поверх образцов
    let oid = next();
    let opid = next();
    doc.objects.push(Object {
        id: oid,
        name: "Метка со штриховкой".into(),
        origin: [cx + 8.0, cy + 76.0 - 22.0],
        size: [45.0, 12.0],
        shape: Shape::Rect,
    });
    doc.operations.push(Operation {
        id: opid,
        object_id: oid,
        mode: Mode::Fill,
        speed_mm_s: 60.0,
        power_pct: 30.0,
        passes: 1,
        spacing_mm: 0.4,
        angle_deg: 45.0,
        enabled: true,
        preset_provenance: None,
    });
    // гравировка эллипса калибровки справа
    let oid = next();
    let opid = next();
    doc.objects.push(Object {
        id: oid,
        name: "Эллипс калибровки".into(),
        origin: [cx + 60.0, cy + 8.0],
        size: [55.0, 24.0],
        shape: Shape::Ellipse,
    });
    doc.operations.push(Operation {
        id: opid,
        object_id: oid,
        mode: Mode::Engrave,
        speed_mm_s: 30.0,
        power_pct: 25.0,
        passes: 1,
        spacing_mm: 0.3,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    // внешний контур купона — рез, ПОСЛЕДНИМ
    let oid = next();
    let opid = next();
    doc.objects.push(Object {
        id: oid,
        name: "Контур купона (рез — последний)".into(),
        origin: [cx, cy],
        size: [125.0, 76.0],
        shape: Shape::Rect,
    });
    doc.operations.push(Operation {
        id: opid,
        object_id: oid,
        mode: Mode::Cut,
        speed_mm_s: 8.0,
        power_pct: 85.0,
        passes: 1,
        spacing_mm: 0.3,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    doc
}

/// Инженерная демо-панель «Панель энкодера P-07»: фасадная панель с
/// фасками, 4 монтажными отверстиями, утопленной нишей, прорезями,
/// кольцом энкодера с рисками, штрихованным шильдом и матрицей образцов
/// 2×3. Вся геометрия векторная на миллиметровой сетке, внутренняя
/// обработка раньше наружного реза. Не более 25 слоёв-объектов.
#[allow(unused_assignments)]
pub fn studio_demo() -> Document {
    let mut doc = Document::new("Панель энкодера P-07");
    doc.bed_mm = [220.0, 160.0];
    let mut id = 1u64;
    macro_rules! next_id {
        () => {{
            let v = id;
            id += 1;
            v
        }};
    }
    // утилита нормализации мировых точек в объект
    fn path_object(id: u64, name: &str, world: &[Vec<[f64; 2]>], closed: bool) -> Result<Object> {
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for c in world {
            for p in c {
                min[0] = min[0].min(p[0]);
                min[1] = min[1].min(p[1]);
                max[0] = max[0].max(p[0]);
                max[1] = max[1].max(p[1]);
            }
        }
        let size = [max[0] - min[0], max[1] - min[1]];
        let mut contours = Vec::new();
        for c in world {
            let norm: Vec<[f64; 2]> = c
                .iter()
                .map(|p| {
                    [
                        if size[0] > 0.0 {
                            (p[0] - min[0]) / size[0]
                        } else {
                            0.0
                        },
                        if size[1] > 0.0 {
                            (p[1] - min[1]) / size[1]
                        } else {
                            0.0
                        },
                    ]
                })
                .collect();
            contours.push(Contour {
                points: norm,
                closed,
            });
        }
        Ok(Object {
            id,
            name: name.into(),
            origin: min,
            size,
            shape: Shape::Path { contours },
        })
    }

    let mut objects: Vec<Object> = Vec::new();
    let mut operations: Vec<Operation> = Vec::new();
    macro_rules! push {
        ($obj:expr, $mode:expr, $speed:expr, $power:expr, $spacing:expr, $angle:expr) => {{
            let obj = $obj;
            let opid = id;
            id += 1;
            operations.push(Operation {
                id: opid,
                object_id: obj.id,
                mode: $mode,
                speed_mm_s: $speed,
                power_pct: $power,
                passes: 1,
                spacing_mm: $spacing,
                angle_deg: $angle,
                enabled: true,
                preset_provenance: None,
            });
            objects.push(obj);
        }};
    }

    let cx = 110.0; // центр панели по X
    let cy = 80.0; // центр панели по Y

    // ---- 1. кольцо энкодера: два концентрических контура (гравировка) ----
    let ring = |r: f64, n: usize| -> Vec<[f64; 2]> {
        (0..n)
            .map(|i| {
                let t = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
                [
                    ((cx + r * t.cos()) * 1000.0).round() / 1000.0,
                    ((cy + r * t.sin()) * 1000.0).round() / 1000.0,
                ]
            })
            .collect()
    };
    let ring_pts: Vec<Vec<[f64; 2]>> = vec![ring(28.0, 96), ring(24.0, 96)];
    let oid = next_id!();
    let obj = path_object(oid, "Кольцо энкодера", &ring_pts, true).unwrap();
    push!(obj, Mode::Engrave, 30.0, 25.0, 0.3, 0.0);

    // ---- 2. риски дуги энкодера: 24 коротких штриха в одном объекте ----
    let mut ticks: Vec<Vec<[f64; 2]>> = Vec::new();
    for i in 0..24 {
        let t = 2.0 * std::f64::consts::PI * i as f64 / 24.0;
        let (c, s) = (t.cos(), t.sin());
        let (r1, r2) = (29.0, if i % 6 == 0 { 33.0 } else { 31.0 });
        ticks.push(vec![
            [
                ((cx + r1 * c) * 1000.0).round() / 1000.0,
                ((cy + r1 * s) * 1000.0).round() / 1000.0,
            ],
            [
                ((cx + r2 * c) * 1000.0).round() / 1000.0,
                ((cy + r2 * s) * 1000.0).round() / 1000.0,
            ],
        ]);
    }
    let oid = next_id!();
    let obj = path_object(oid, "Риски шкалы энкодера", &ticks, false).unwrap();
    push!(obj, Mode::Engrave, 40.0, 30.0, 0.3, 0.0);

    // ---- 3. утопленная ниша панели (гравировка контура) ----
    let niche = vec![vec![
        [cx - 44.0, cy - 44.0],
        [cx + 44.0, cy - 44.0],
        [cx + 44.0, cy + 44.0],
        [cx - 44.0, cy + 44.0],
        [cx - 44.0, cy - 44.0],
    ]];
    let oid = next_id!();
    let obj = path_object(oid, "Ниша панели", &niche, true).unwrap();
    push!(obj, Mode::Engrave, 35.0, 22.0, 0.3, 0.0);

    // ---- 4. вентиляционные прорези: 5 штрихов справа от кольца ----
    let mut slots: Vec<Vec<[f64; 2]>> = Vec::new();
    for i in 0..5 {
        let y = cy - 20.0 + i as f64 * 10.0;
        slots.push(vec![[cx + 40.0, y], [cx + 60.0, y]]);
    }
    let oid = next_id!();
    let obj = path_object(oid, "Прорези вентиляции", &slots, false).unwrap();
    push!(obj, Mode::Engrave, 45.0, 28.0, 0.3, 0.0);

    // ---- 5. шильд со штриховкой (заливка) слева ----
    objects.push(Object {
        id: next_id!(),
        name: "Шильд «P-07»".into(),
        origin: [cx - 62.0, cy - 14.0],
        size: [22.0, 28.0],
        shape: Shape::Rect,
    });
    let badge_obj = objects.last().unwrap().id;
    let opid = next_id!();
    operations.push(Operation {
        id: opid,
        object_id: badge_obj,
        mode: Mode::Fill,
        speed_mm_s: 60.0,
        power_pct: 30.0,
        passes: 1,
        spacing_mm: 0.4,
        angle_deg: 45.0,
        enabled: true,
        preset_provenance: None,
    });

    // ---- 6. матрица образцов 2×3 вдоль нижней кромки ----
    let speeds = [15.0, 30.0];
    let powers = [30.0, 50.0, 70.0];
    let (cell, gap) = (8.0, 3.0);
    let pitch = cell + gap;
    let mx = cx - (3.0 * pitch - gap) / 2.0;
    let my = 12.0;
    for (row, speed) in speeds.iter().enumerate() {
        for (col, power) in powers.iter().enumerate() {
            let oid = next_id!();
            objects.push(Object {
                id: oid,
                name: format!(
                    "Образец c{}r{} · {} мм/с · {}%",
                    col + 1,
                    row + 1,
                    speed,
                    power
                ),
                origin: [mx + col as f64 * pitch, my + row as f64 * pitch],
                size: [cell, cell],
                shape: Shape::Rect,
            });
            let opid = next_id!();
            operations.push(Operation {
                id: opid,
                object_id: oid,
                mode: Mode::Engrave,
                speed_mm_s: *speed,
                power_pct: *power,
                passes: 1,
                spacing_mm: 0.3,
                angle_deg: 0.0,
                enabled: true,
                preset_provenance: None,
            });
        }
    }

    // ---- 7. монтажные отверстия: 4 кольца (рез) ----
    let hole = |hx: f64, hy: f64| -> Vec<Vec<[f64; 2]>> {
        vec![
            (0..48)
                .map(|i| {
                    let t = 2.0 * std::f64::consts::PI * i as f64 / 48.0;
                    [
                        ((hx + 3.0 * t.cos()) * 1000.0).round() / 1000.0,
                        ((hy + 3.0 * t.sin()) * 1000.0).round() / 1000.0,
                    ]
                })
                .collect(),
        ]
    };
    for (hx, hy) in [
        (cx - 70.0, cy - 55.0),
        (cx + 70.0, cy - 55.0),
        (cx - 70.0, cy + 55.0),
        (cx + 70.0, cy + 55.0),
    ] {
        let oid = next_id!();
        let obj = path_object(oid, "Монтажное отверстие M3", &hole(hx, hy), true).unwrap();
        push!(obj, Mode::Cut, 10.0, 80.0, 0.3, 0.0);
    }

    // ---- 8. внешний контур панели с фасками — РЕЗ, ПОСЛЕДНИМ ----
    let (w2, h2, ch) = (90.0, 70.0, 6.0); // полуразмеры и фаска
    let plate = vec![vec![
        [cx - w2 + ch, cy - h2],
        [cx + w2 - ch, cy - h2],
        [cx + w2, cy - h2 + ch],
        [cx + w2, cy + h2 - ch],
        [cx + w2 - ch, cy + h2],
        [cx - w2 + ch, cy + h2],
        [cx - w2, cy + h2 - ch],
        [cx - w2, cy - h2 + ch],
        [cx - w2 + ch, cy - h2],
    ]];
    let oid = next_id!();
    let obj = path_object(oid, "Контур панели (рез — последний)", &plate, true).unwrap();
    push!(obj, Mode::Cut, 8.0, 85.0, 0.3, 0.0);

    doc.objects = objects;
    doc.operations = operations;
    doc
}
