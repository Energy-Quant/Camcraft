//! Тесты постпроцессора GRBL.

use photon_cam::grbl::grbl;
use photon_cam::model::*;
use photon_cam::plan::plan;

fn doc_with_stroke(speed: f64, power: f64) -> (Document, Vec<Stroke>) {
    let mut doc = Document::new("t");
    doc.s_max = 500;
    doc.objects.push(Object {
        id: 1,
        name: "r".into(),
        origin: [1.0, 2.0],
        size: [10.0, 10.0],
        shape: Shape::Rect,
    });
    doc.operations.push(Operation {
        id: 2,
        object_id: 1,
        mode: Mode::Cut,
        speed_mm_s: speed,
        power_pct: power,
        passes: 1,
        spacing_mm: 0.3,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    let strokes = plan(&doc).unwrap();
    (doc, strokes)
}

#[test]
fn header_order_and_units() {
    let (doc, strokes) = doc_with_stroke(15.0, 20.0);
    let g = grbl(&doc, &strokes).unwrap();
    assert!(g.is_ascii(), "только ASCII");
    let lines: Vec<&str> = g.lines().collect();
    assert_eq!(&lines[..5], ["M5", "G21", "G90", "G94", "G54"]);
    assert!(g.ends_with("M5\n"), "программа завершается M5");
    assert!(!g.contains("G92"), "без G92");
    assert!(
        !g.contains("G28") && !g.contains("G0 X0 Y0\nM5"),
        "без возврата в ноль"
    );
}

#[test]
fn feed_and_power_conversion() {
    // 15 мм/с -> F900; 20% от s_max=500 -> S100
    let (doc, strokes) = doc_with_stroke(15.0, 20.0);
    let g = grbl(&doc, &strokes).unwrap();
    assert!(g.contains("F900"), "F в мм/мин: {g}");
    assert!(g.contains("S100"), "S по шкале $30: {g}");
}

#[test]
fn m5_before_every_rapid() {
    let (doc, strokes) = doc_with_stroke(15.0, 20.0);
    let g = grbl(&doc, &strokes).unwrap();
    let lines: Vec<&str> = g.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("G0 ") {
            assert_eq!(lines[i - 1], "M5", "перед каждым быстрым ходом — M5");
        }
    }
    // M4 S0 перед рабочими строками
    let m4 = lines.iter().position(|l| *l == "M4 S0").unwrap();
    assert!(lines[m4 + 1].starts_with("G1 "));
}

#[test]
fn explicit_y_and_precision() {
    let (doc, strokes) = doc_with_stroke(10.0, 50.0);
    let g = grbl(&doc, &strokes).unwrap();
    for line in g
        .lines()
        .filter(|l| l.starts_with("G0 ") || l.starts_with("G1 "))
    {
        assert!(line.contains('Y'), "явная Y в каждом ходе: {line}");
    }
    // координаты: прямоугольник из (1,2) — первая точка ровно X1 Y2
    assert!(g.contains("G0 X1 Y2\n"), "точность без шума: {g}");
}

#[test]
fn small_feature_precision() {
    // объект с координатами тысячных миллиметра не округляется в ноль
    let mut doc = Document::new("t");
    doc.objects.push(Object {
        id: 1,
        name: "tiny".into(),
        origin: [0.001, 0.002],
        size: [0.005, 0.005],
        shape: Shape::Rect,
    });
    doc.operations.push(Operation {
        id: 2,
        object_id: 1,
        mode: Mode::Cut,
        speed_mm_s: 5.0,
        power_pct: 10.0,
        passes: 1,
        spacing_mm: 0.3,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    let strokes = plan(&doc).unwrap();
    let g = grbl(&doc, &strokes).unwrap();
    assert!(g.contains("X0.001"), "тысячные сохраняются: {g}");
    assert!(g.contains("Y0.002"));
}

#[test]
fn zero_power_strokes_skipped() {
    let (mut doc, _) = doc_with_stroke(15.0, 0.0);
    doc.operations[0].power_pct = 0.0;
    let strokes = plan(&doc).unwrap();
    let g = grbl(&doc, &strokes).unwrap();
    assert!(!g.contains("G1"), "нулевая мощность не исполняется");
}

// ---------- ревизия: квантование микрон ----------

#[test]
fn submicron_stroke_rejected() {
    let doc = Document::new("t");
    // штрих короче разрешения 0.001 мм: схлопывается — ошибка, не молчаливый файл
    let strokes = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![[10.0, 10.0], [10.0004, 10.0004]],
        speed_mm_s: 10.0,
        power_pct: 50.0,
    }];
    let r = grbl(&doc, &strokes);
    assert!(matches!(r, Err(photon_cam::Error::Degenerate(_))), "{r:?}");
}

#[test]
fn exact_duplicate_points_skipped() {
    let doc = Document::new("t");
    let strokes = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![
            [0.0, 0.0],
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 0.0],
            [10.0, 10.0],
        ],
        speed_mm_s: 10.0,
        power_pct: 50.0,
    }];
    let g = grbl(&doc, &strokes).unwrap();
    assert_eq!(
        g.matches("G1 X10 Y0").count(),
        1,
        "дубли точек не выводятся: {g}"
    );
    assert!(g.contains("G1 X10 Y10"));
}

#[test]
fn power_rounding_to_zero_explained() {
    // s_max=2, power=10% → S0.2 → округление в 0: должна быть ошибка, а не
    // программа с ложным жжением нулём
    let mut doc = Document::new("t");
    doc.s_max = 2;
    let strokes = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![[0.0, 0.0], [10.0, 0.0]],
        speed_mm_s: 10.0,
        power_pct: 10.0,
    }];
    let r = grbl(&doc, &strokes);
    assert!(matches!(r, Err(photon_cam::Error::OutOfRange(_))), "{r:?}");
}

// ---------- ревизия 3: строгая валидация штрихов ----------

#[test]
fn subgrid_segment_inside_valid_polyline_rejected() {
    // середина полилинии сегментами 0.0002 мм — ниже сетки; концы нормальные
    let doc = Document::new("t");
    let strokes = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0002, 0.0], // отлична от предыдущей, но квантуется в ту же сетку
            [10.0, 10.0],
        ],
        speed_mm_s: 10.0,
        power_pct: 50.0,
    }];
    let r = grbl(&doc, &strokes);
    assert!(matches!(r, Err(photon_cam::Error::Degenerate(_))), "{r:?}");
}

#[test]
fn exact_float_duplicates_still_pass() {
    let doc = Document::new("t");
    let strokes = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
        speed_mm_s: 10.0,
        power_pct: 50.0,
    }];
    assert!(grbl(&doc, &strokes).is_ok());
}

#[test]
fn out_of_bed_stroke_rejected() {
    let doc = Document::new("t"); // стол по умолчанию 300×200
    let strokes = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![[0.0, 0.0], [350.0, 0.0]],
        speed_mm_s: 10.0,
        power_pct: 50.0,
    }];
    let r = grbl(&doc, &strokes);
    assert!(matches!(r, Err(photon_cam::Error::OutOfBed(_))), "{r:?}");
}

#[test]
fn negative_power_and_overspeed_rejected() {
    let doc = Document::new("t");
    let bad = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![[0.0, 0.0], [10.0, 0.0]],
        speed_mm_s: 10.0,
        power_pct: -5.0,
    }];
    assert!(grbl(&doc, &bad).is_err());
    let fast = vec![photon_cam::Stroke {
        operation_id: 1,
        points: vec![[0.0, 0.0], [10.0, 0.0]],
        speed_mm_s: 2000.0,
        power_pct: 50.0,
    }];
    assert!(grbl(&doc, &fast).is_err());
}

#[test]
fn matrix_csv_invalid_spec_err() {
    let spec = photon_cam::plan::MatrixSpec {
        origin: [0.0, 0.0],
        cell_mm: 10.0,
        gap_mm: 2.0,
        speeds_mm_s: vec![0.0], // нулевая скорость недопустима
        powers_pct: vec![20.0],
        mode: photon_cam::Mode::Engrave,
    };
    assert!(photon_cam::plan::matrix_csv(&spec).is_err());
    let good = photon_cam::plan::MatrixSpec {
        speeds_mm_s: vec![10.0],
        ..spec
    };
    assert!(photon_cam::plan::matrix_csv(&good).is_ok());
}

#[test]
fn demo_document_exports_cleanly() {
    // встроенный демо-документ обязан проходить строгий экспорт целиком
    let doc = photon_cam::demo::demo_document();
    let p = photon_cam::plan::plan(&doc).unwrap();
    let g = grbl(&doc, &p).unwrap();
    assert!(g.ends_with("M5\n"));
}
