//! Тесты планировщика: штриховка квадрата и «бублика», растр, экспорт.

use photon_cam::model::*;
use photon_cam::plan::*;

fn rect_obj(id: u64, origin: [f64; 2], size: [f64; 2]) -> Object {
    Object {
        id,
        name: format!("obj{id}"),
        origin,
        size,
        shape: Shape::Rect,
    }
}

fn op(id: u64, object_id: u64, mode: Mode) -> Operation {
    Operation {
        id,
        object_id,
        mode,
        speed_mm_s: 15.0,
        power_pct: 20.0,
        passes: 1,
        spacing_mm: 1.0,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    }
}

fn doc_with(obj: Object, operation: Operation) -> Document {
    let mut doc = Document::new("test");
    doc.objects.push(obj);
    doc.operations.push(operation);
    doc
}

#[test]
fn fill_square_rows() {
    // квадрат 10×10 мм, шаг 1 мм, угол 0: строки с y=0.5 по 9.5 => 10 строк
    let doc = doc_with(rect_obj(1, [0.0, 0.0], [10.0, 10.0]), op(2, 1, Mode::Fill));
    let strokes = plan(&doc).unwrap();
    assert_eq!(strokes.len(), 10, "ожидалось 10 строк штриховки");
    let mut ys: Vec<f64> = strokes.iter().map(|s| s.points[0][1]).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!((ys[0] - 0.5).abs() < 1e-9, "первая строка ymin+spacing/2");
    assert!((ys[9] - 9.5).abs() < 1e-9);
    // каждая строка — отдельный штрих от x=0 до x=10
    for s in &strokes {
        assert_eq!(s.points.len(), 2);
        let (x0, x1) = (s.points[0][0], s.points[1][0]);
        assert!((x0 - x1).abs() == 10.0, "интервал во всю ширину");
        assert!(
            (s.points[0][1] - s.points[1][1]).abs() < 1e-9,
            "строка горизонтальна"
        );
    }
    // чередование направления: соседние строки идут в противоход
    let mut sorted = strokes.clone();
    sorted.sort_by(|a, b| a.points[0][1].partial_cmp(&b.points[0][1]).unwrap());
    assert!(
        sorted[0].points[0][0] < sorted[0].points[1][0],
        "чётная строка слева направо"
    );
    assert!(
        sorted[1].points[0][0] > sorted[1].points[1][0],
        "нечётная справа налево"
    );
}

fn donut_doc(angle: f64) -> Document {
    // кольцо: наружный 20×20, отверстие 10×10 в центре — один объект, два кольца
    let outer = vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];
    let inner = vec![[5.0, 5.0], [5.0, 15.0], [15.0, 15.0], [15.0, 5.0]];
    let (c1, _, _) = Contour::normalize_from_mm(&outer, true).unwrap();
    let (c2, _, _) = Contour::normalize_from_mm(&inner, true).unwrap();
    // кольца нормализуются относительно общего bbox — собираем вручную
    let obj = Object {
        id: 1,
        name: "donut".into(),
        origin: [0.0, 0.0],
        size: [20.0, 20.0],
        shape: Shape::Path {
            contours: vec![
                Contour {
                    points: c1.points,
                    closed: true,
                },
                Contour {
                    points: inner.iter().map(|p| [p[0] / 20.0, p[1] / 20.0]).collect(),
                    closed: true,
                },
            ],
        },
    };
    let _ = c2;
    let mut operation = op(2, 1, Mode::Fill);
    operation.angle_deg = angle;
    doc_with(obj, operation)
}

#[test]
fn fill_donut_hole_not_traversed() {
    let doc = donut_doc(0.0);
    let strokes = plan(&doc).unwrap();
    assert!(!strokes.is_empty());
    for s in &strokes {
        let y = s.points[0][1];
        let x_min = s.points[0][0].min(s.points[1][0]);
        let x_max = s.points[0][0].max(s.points[1][0]);
        if y > 5.0 + 1e-9 && y < 15.0 - 1e-9 {
            // строки через зону отверстия не заходят внутрь (5..15)
            assert!(
                x_max <= 5.0 + 1e-6 || x_min >= 15.0 - 1e-6,
                "штрих внутри отверстия: y={y}, x {x_min}..{x_max}"
            );
        }
    }
    // строки в зоне отверстия должны быть разбиты на два интервала
    let mid_rows: Vec<&Stroke> = strokes
        .iter()
        .filter(|s| s.points[0][1] > 5.0 && s.points[0][1] < 15.0)
        .collect();
    assert!(mid_rows.len() >= 2, "отверстие делит строки");
}

#[test]
fn fill_angled_invariants() {
    let doc = donut_doc(45.0);
    let strokes = plan(&doc).unwrap();
    assert!(!strokes.is_empty(), "наклонная штриховка строится");
    // все штрихи параллельны направлению 45°: dy/dx == ±tan(45°) = 1
    for s in strokes.iter().take(20) {
        let dx = s.points[1][0] - s.points[0][0];
        let dy = s.points[1][1] - s.points[0][1];
        if dx.abs() > 1e-9 {
            assert!((dy / dx - 1.0).abs() < 1e-6, "строка под +45°");
        }
    }
    // все точки внутри bbox объекта
    for s in &strokes {
        for p in &s.points {
            assert!(p[0] >= -1e-6 && p[0] <= 20.0 + 1e-6 && p[1] >= -1e-6 && p[1] <= 20.0 + 1e-6);
        }
    }
}

#[test]
fn fill_open_contour_rejected() {
    let pts = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
    let (c, _, _) = Contour::normalize_from_mm(&pts, false).unwrap();
    let obj = Object {
        id: 1,
        name: "open".into(),
        origin: [0.0, 0.0],
        size: [10.0, 10.0],
        shape: Shape::Path { contours: vec![c] },
    };
    let doc = doc_with(obj, op(2, 1, Mode::Fill));
    let err = plan(&doc).unwrap_err();
    assert!(matches!(err, Error::FillOpenContour(_)), "получили {err}");
}

#[test]
fn fill_narrow_shape_single_centered_row() {
    // полоса 10×0.5 мм при шаге 1 мм: одна центрированная строка
    let doc = doc_with(rect_obj(1, [0.0, 0.0], [10.0, 0.5]), op(2, 1, Mode::Fill));
    let strokes = plan(&doc).unwrap();
    assert_eq!(strokes.len(), 1);
    assert!((strokes[0].points[0][1] - 0.25).abs() < 1e-9);
}

#[test]
fn raster_black_white_top_y() {
    // растр 4×4: верхняя строка пикселей чёрная, нижняя белая
    let mut gray = vec![255u8; 16];
    for g in gray.iter_mut().take(4) {
        *g = 0; // строка 0 — верх образа
    }
    let obj = Object {
        id: 1,
        name: "raster".into(),
        origin: [0.0, 0.0],
        size: [4.0, 4.0],
        shape: Shape::Raster {
            width: 4,
            height: 4,
            gray: std::sync::Arc::new(gray),
        },
    };
    let mut operation = op(2, 1, Mode::Raster);
    operation.power_pct = 50.0;
    operation.spacing_mm = 1.0;
    let doc = doc_with(obj, operation);
    let strokes = plan(&doc).unwrap();
    assert_eq!(strokes.len(), 1, "белые строки пропускаются");
    let s = &strokes[0];
    // верхняя строка пикселей -> максимальный Y (центр строки: 4 - 0.5 = 3.5)
    assert!((s.points[0][1] - 3.5).abs() < 1e-9, "y={}", s.points[0][1]);
    // чёрное = вся выбранная мощность
    assert!((s.power_pct - 50.0).abs() < 1e-9);
    assert!((s.points[1][0] - s.points[0][0]).abs() == 4.0);
}

#[test]
fn raster_gray_scales_power() {
    // средне-серый пиксель: мощность пропорциональна темноте
    let mut gray = vec![255u8; 4];
    gray[0] = 128;
    gray[1] = 128;
    let obj = Object {
        id: 1,
        name: "raster".into(),
        origin: [0.0, 0.0],
        size: [2.0, 2.0],
        shape: Shape::Raster {
            width: 2,
            height: 2,
            gray: std::sync::Arc::new(gray),
        },
    };
    let mut operation = op(2, 1, Mode::Raster);
    operation.power_pct = 100.0;
    operation.spacing_mm = 1.0;
    let doc = doc_with(obj, operation);
    let strokes = plan(&doc).unwrap();
    assert_eq!(strokes.len(), 1);
    let expect = 100.0 * (255.0 - 128.0) / 255.0;
    assert!((strokes[0].power_pct - expect).abs() < 0.5);
}

#[test]
fn cut_rect_closure_and_passes() {
    let mut operation = op(2, 1, Mode::Cut);
    operation.passes = 3;
    let doc = doc_with(rect_obj(1, [0.0, 0.0], [10.0, 10.0]), operation);
    let strokes = plan(&doc).unwrap();
    assert_eq!(strokes.len(), 3, "три прохода");
    let s = &strokes[0];
    assert_eq!(s.points.len(), 5, "4 угла + замыкание");
    assert_eq!(s.points.first(), s.points.last());
}

#[test]
fn ellipse_polygonized_bounded() {
    let obj = Object {
        id: 1,
        name: "e".into(),
        origin: [0.0, 0.0],
        size: [50.0, 20.0],
        shape: Shape::Ellipse,
    };
    let doc = doc_with(obj, op(2, 1, Mode::Engrave));
    let strokes = plan(&doc).unwrap();
    assert_eq!(strokes.len(), 1);
    let n = strokes[0].points.len();
    assert!(n > 30 && n <= 721, "сегментов {n} в разумных пределах");
    // хордовый допуск: точки недалеко от идеального эллипса
    for p in &strokes[0].points {
        let nx = (p[0] - 25.0) / 25.0;
        let ny = (p[1] - 10.0) / 10.0;
        let r = (nx * nx + ny * ny).sqrt();
        assert!((r - 1.0).abs() < 0.02, "точка эллипса r={r}");
    }
}

#[test]
fn matrix_2x3_all_combinations() {
    let spec = MatrixSpec {
        origin: [0.0, 0.0],
        cell_mm: 10.0,
        gap_mm: 2.0,
        speeds_mm_s: vec![5.0, 10.0, 20.0],
        powers_pct: vec![25.0, 50.0],
        mode: Mode::Fill,
    };
    let (objects, operations) = generate_matrix(&spec, 1, [300.0, 200.0]).unwrap();
    assert_eq!(objects.len(), 6);
    assert_eq!(operations.len(), 6);
    // все комбинации скорость × мощность присутствуют
    let mut combos: Vec<(u64, u64)> = operations
        .iter()
        .map(|op| (op.speed_mm_s as u64, op.power_pct as u64))
        .collect();
    combos.sort();
    assert_eq!(
        combos,
        vec![(5, 25), (5, 50), (10, 25), (10, 50), (20, 25), (20, 50)]
    );
    // X = колонки мощности, Y = строки скорости снизу вверх
    let pitch = 12.0;
    let mut by_speed: std::collections::HashMap<u64, Vec<&Object>> =
        std::collections::HashMap::new();
    for op in &operations {
        let obj = objects.iter().find(|o| o.id == op.object_id).unwrap();
        by_speed.entry(op.speed_mm_s as u64).or_default().push(obj);
    }
    let slow = &by_speed[&5];
    assert!(
        slow.iter().all(|o| o.origin[1] == 0.0),
        "самые медленные — нижняя строка"
    );
    let fast = &by_speed[&20];
    assert!(
        fast.iter()
            .all(|o| (o.origin[1] - 2.0 * pitch).abs() < 1e-9)
    );
    // имена содержат позицию, скорость и мощность
    for op in &operations {
        let obj = objects.iter().find(|o| o.id == op.object_id).unwrap();
        assert!(obj.name.contains("Ячейка"), "{}", obj.name);
        assert!(obj.name.contains(&photon_cam::plan::fmt_num(op.speed_mm_s)));
    }
    // мощности растут слева направо внутри строки
    let mut row: Vec<(&Object, &Operation)> = operations
        .iter()
        .filter(|op| op.speed_mm_s == 5.0)
        .map(|op| (objects.iter().find(|o| o.id == op.object_id).unwrap(), op))
        .collect();
    row.sort_by(|a, b| a.0.origin[0].partial_cmp(&b.0.origin[0]).unwrap());
    assert!(row[0].1.power_pct < row[1].1.power_pct);
}

#[test]
fn matrix_rejects_bad_input() {
    let base = MatrixSpec {
        origin: [0.0, 0.0],
        cell_mm: 10.0,
        gap_mm: 2.0,
        speeds_mm_s: vec![5.0],
        powers_pct: vec![25.0],
        mode: Mode::Cut,
    };
    // пустые списки
    let mut s = base.clone();
    s.speeds_mm_s = vec![];
    assert!(generate_matrix(&s, 1, [300.0, 200.0]).is_err());
    // повторы/неотсортированное
    let mut s = base.clone();
    s.powers_pct = vec![50.0, 50.0];
    assert!(generate_matrix(&s, 1, [300.0, 200.0]).is_err());
    let mut s = base.clone();
    s.powers_pct = vec![80.0, 20.0];
    assert!(generate_matrix(&s, 1, [300.0, 200.0]).is_err());
    // не помещается — отказ, а не обрезка
    let mut s = base.clone();
    s.origin = [295.0, 0.0];
    assert!(generate_matrix(&s, 1, [300.0, 200.0]).is_err());
    // растровый режим отклонён
    let mut s = base.clone();
    s.mode = Mode::Raster;
    assert!(generate_matrix(&s, 1, [300.0, 200.0]).is_err());
}

#[test]
fn operation_order_explicit_and_reorder() {
    // один объект, две операции; порядок плана — порядок операций
    let mut doc = Document::new("t");
    doc.objects.push(rect_obj(1, [0.0, 0.0], [10.0, 10.0]));
    let mut a = op(2, 1, Mode::Engrave);
    a.speed_mm_s = 11.0;
    let mut b = op(3, 1, Mode::Engrave);
    b.speed_mm_s = 22.0;
    doc.operations.push(a.clone());
    doc.operations.push(b.clone());
    let strokes = plan(&doc).unwrap();
    assert_eq!(strokes[0].operation_id, 2);
    assert_eq!(strokes[1].operation_id, 3);

    let mut ed = photon_cam::editor::Editor::new(doc);
    ed.reorder_operation(2, 1).unwrap();
    let strokes = plan(&ed.doc).unwrap();
    assert_eq!(
        strokes[0].operation_id, 3,
        "после обмена первой идёт операция 3"
    );
    assert_eq!(strokes[1].operation_id, 2);
}

#[test]
fn shape_referenced_twice() {
    // один объект обрабатывается дважды разными способами
    let mut doc = Document::new("t");
    doc.objects.push(rect_obj(1, [0.0, 0.0], [10.0, 10.0]));
    doc.operations.push(op(2, 1, Mode::Engrave));
    let mut fill = op(3, 1, Mode::Fill);
    fill.spacing_mm = 2.0;
    doc.operations.push(fill);
    let strokes = plan(&doc).unwrap();
    assert!(strokes.iter().any(|s| s.operation_id == 2));
    assert!(strokes.iter().any(|s| s.operation_id == 3));
}

// ---------- ревизия: растр и численные пределы ----------

#[test]
fn raster_odd_row_reverse_and_gray251_burns() {
    // 2 строки × 3 колонки: верхняя строка (row 0 — верх изображения = max Y)
    use std::sync::Arc;
    let mut doc = Document::new("t");
    // верхний ряд: 251 (не белый — жжётся!), белый, тёмный
    // нижний ряд: тёмный, белый, 251
    let gray = vec![251u8, 255, 10, 10, 255, 251];
    doc.objects.push(Object {
        id: 1,
        name: "r".into(),
        origin: [0.0, 0.0],
        size: [30.0, 20.0],
        shape: Shape::Raster {
            width: 3,
            height: 2,
            gray: Arc::new(gray),
        },
    });
    doc.operations.push(Operation {
        id: 2,
        object_id: 1,
        mode: Mode::Raster,
        speed_mm_s: 100.0,
        power_pct: 100.0,
        passes: 1,
        spacing_mm: 0.05, // мелкий шаг — каждая пиксельная строка
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    let strokes = plan(&doc).unwrap();
    assert!(!strokes.is_empty());
    // группируем по Y: верхняя строка (y≈15) слева направо, нижняя (y≈5) справа налево
    let mut rows: std::collections::BTreeMap<i64, Vec<&photon_cam::Stroke>> = Default::default();
    for s in &strokes {
        rows.entry((s.points[0][1] * 100.0) as i64)
            .or_default()
            .push(s);
    }
    assert_eq!(rows.len(), 2, "две скан-строки: {rows:?}");
    let top = rows.iter().next_back().unwrap().1;
    let bottom = rows.iter().next().unwrap().1;
    // верхняя (чётная): x возрастает в каждой серии
    for s in top {
        assert!(
            s.points[1][0] > s.points[0][0],
            "чётная строка слева направо"
        );
    }
    // нижняя (нечётная): направление справа налево
    for s in bottom {
        assert!(
            s.points[1][0] < s.points[0][0],
            "нечётная строка справа налево: {:?}",
            s.points
        );
    }
    // серый 251 не пропущен: мощность пропорциональна 1 - 251/255
    let p251 = top
        .iter()
        .chain(bottom.iter())
        .any(|s| (s.power_pct - 100.0 * 4.0 / 255.0).abs() < 0.5);
    assert!(p251, "яркость 251 должна жечься с малой мощностью");
}

#[test]
fn tiny_spacing_fill_is_limit_not_hang() {
    let mut doc = Document::new("t");
    doc.objects.push(Object {
        id: 1,
        name: "r".into(),
        origin: [0.0, 0.0],
        size: [100.0, 100.0],
        shape: Shape::Rect,
    });
    doc.operations.push(Operation {
        id: 2,
        object_id: 1,
        mode: Mode::Fill,
        speed_mm_s: 10.0,
        power_pct: 10.0,
        passes: 1,
        spacing_mm: 1e-9,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    let r = plan(&doc);
    assert!(matches!(r, Err(photon_cam::Error::Limit(_))), "{r:?}");
}

#[test]
fn zero_power_op_yields_no_strokes() {
    let mut doc = Document::new("t");
    doc.objects.push(Object {
        id: 1,
        name: "r".into(),
        origin: [0.0, 0.0],
        size: [10.0, 10.0],
        shape: Shape::Rect,
    });
    doc.operations.push(Operation {
        id: 2,
        object_id: 1,
        mode: Mode::Cut,
        speed_mm_s: 10.0,
        power_pct: 0.0,
        passes: 1,
        spacing_mm: 0.3,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    let strokes = plan(&doc).unwrap();
    assert!(strokes.is_empty(), "нулевая мощность — без жжёных штрихов");
}
