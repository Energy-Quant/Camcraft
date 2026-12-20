use photon_cam::model::Contour;
use photon_cam::preflight::{Report, Severity, Target, inspect};
use photon_cam::{Document, Mode, Object, Operation, Shape};

fn vector_job() -> Document {
    let mut doc = Document::new("Контурная гравировка");
    doc.objects.push(Object {
        id: 11,
        name: "Открытый контур".into(),
        origin: [10.0, 10.0],
        size: [10.0, 0.0],
        shape: Shape::Path {
            contours: vec![Contour {
                points: vec![[0.0, 0.0], [1.0, 0.0]],
                closed: false,
            }],
        },
    });
    doc.operations.push(Operation {
        id: 21,
        object_id: 11,
        mode: Mode::Engrave,
        speed_mm_s: 10.0,
        power_pct: 20.0,
        passes: 2,
        spacing_mm: 0.4,
        angle_deg: 0.0,
        enabled: true,
        preset_provenance: None,
    });
    doc
}

fn add_raster(doc: &mut Document, gray: u8, enabled: bool) {
    doc.objects.push(Object {
        id: 12,
        name: "Растр".into(),
        origin: [2.0, 2.0],
        size: [2.0, 1.0],
        shape: Shape::Raster {
            width: 2,
            height: 1,
            gray: vec![gray, 255].into(),
        },
    });
    doc.operations.push(Operation {
        id: 22,
        object_id: 12,
        mode: Mode::Raster,
        enabled,
        ..doc.operations[0].clone()
    });
}

fn assert_issue(
    report: &Report,
    severity: Severity,
    object_id: Option<u64>,
    operation_id: Option<u64>,
    message: &str,
) {
    let issue = report
        .issues
        .iter()
        .find(|issue| {
            issue.severity == severity
                && issue.object_id == object_id
                && issue.operation_id == operation_id
                && issue.message.contains(message)
        })
        .unwrap_or_else(|| panic!("Нет диагностики «{message}» в {report:?}"));
    for id in object_id.into_iter().chain(operation_id) {
        assert!(issue.message.contains(&id.to_string()), "{issue:?}");
    }
}

fn grbl(doc: &Document) -> photon_cam::Result<String> {
    photon_cam::grbl::grbl(doc, &photon_cam::plan::plan(doc)?)
}

#[test]
fn mixed_raster_and_open_engrave_are_target_specific() {
    let mut doc = vector_job();
    add_raster(&mut doc, 0, true);
    let report = inspect(&doc, Target::Grbl);
    assert!(!report.blocked(), "{report:?}");
    assert!(report.issues.is_empty());
    assert_eq!(grbl(&doc).unwrap().matches("M4 S0").count(), 4);

    #[cfg(feature = "ruida")]
    {
        let report = inspect(&doc, Target::Ruida);
        assert!(report.blocked());
        assert_issue(&report, Severity::Error, Some(12), Some(22), "растр");
        assert!(photon_cam::ruida::export_rd(&doc).is_err());
    }
}

#[test]
fn idle_object_warns_and_disabled_raster_is_explicitly_skipped() {
    let mut doc = vector_job();
    add_raster(&mut doc, 0, false);
    doc.operations[1].power_pct = 0.0;
    doc.objects.push(Object {
        id: 13,
        name: "Без операции".into(),
        shape: Shape::Rect,
        size: [1.0, 1.0],
        ..doc.objects[0].clone()
    });
    let targets = [
        Target::Grbl,
        #[cfg(feature = "ruida")]
        Target::Ruida,
    ];
    for target in targets {
        let report = inspect(&doc, target);
        assert!(!report.blocked(), "{report:?}");
        assert_issue(&report, Severity::Warning, Some(13), None, "операци");
        assert_eq!(report.issues.len(), 1);
    }
    assert!(grbl(&doc).is_ok());
    #[cfg(feature = "ruida")]
    assert!(photon_cam::ruida::export_rd(&doc).is_ok());
}

#[test]
fn empty_job_and_silently_omitted_enabled_operations_block_grbl() {
    let mut doc = vector_job();
    doc.operations[0].enabled = false;
    let report = inspect(&doc, Target::Grbl);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, None, None, "Пустое задание");
    assert_eq!(report.issues.len(), 1);

    doc.operations[0].enabled = true;
    add_raster(&mut doc, 255, true);
    let report = inspect(&doc, Target::Grbl);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(12), Some(22), "штрих");
    assert_eq!(grbl(&doc).unwrap().matches("M4 S0").count(), 2);

    doc.operations[1].power_pct = 0.0;
    let report = inspect(&doc, Target::Grbl);
    assert!(report.blocked());
    assert_issue(
        &report,
        Severity::Error,
        Some(12),
        Some(22),
        "нулевая мощность",
    );
}

#[test]
fn validation_and_planning_errors_keep_ids_even_for_duplicate_names() {
    let mut doc = vector_job();
    add_raster(&mut doc, 0, false);
    doc.objects[1].name = doc.objects[0].name.clone();
    doc.objects[1].origin = [299.5, 2.0];
    let report = inspect(&doc, Target::Grbl);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(12), None, "стола");
    assert!(grbl(&doc).is_err());

    doc.objects.pop();
    doc.operations.pop();
    doc.operations[0].mode = Mode::Fill;
    let report = inspect(&doc, Target::Grbl);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(11), Some(21), "замкнутые");
    assert!(grbl(&doc).is_err());

    doc.operations[0].mode = Mode::Engrave;
    doc.objects[0].size[0] = 0.0000001;
    let report = inspect(&doc, Target::Grbl);
    assert!(report.blocked());
    assert_issue(
        &report,
        Severity::Error,
        Some(11),
        Some(21),
        "нулевой длины",
    );
    assert!(grbl(&doc).is_err());
}

#[test]
fn grbl_validates_quantized_strokes_including_raster_power() {
    let mut doc = vector_job();
    doc.objects[0].size[0] = 0.0002;
    let report = inspect(&doc, Target::Grbl);
    let export_error = grbl(&doc).unwrap_err().to_string();
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(11), Some(21), &export_error);

    doc.objects[0].size[0] = 10.0;
    doc.s_max = 10;
    add_raster(&mut doc, 254, true);
    let report = inspect(&doc, Target::Grbl);
    let export_error = grbl(&doc).unwrap_err().to_string();
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(12), Some(22), &export_error);
}

#[test]
fn grbl_preflight_and_export_enforce_the_rounded_bed_boundary() {
    let mut doc = vector_job();
    doc.bed_mm[0] = 20.3758;
    doc.objects[0].size[0] = doc.bed_mm[0] - doc.objects[0].origin[0];
    let report = inspect(&doc, Target::Grbl);
    assert!(report.blocked());
    let export_error = grbl(&doc).unwrap_err();
    assert!(matches!(export_error, photon_cam::Error::OutOfBed(_)));
    let message = export_error.to_string();
    assert!(message.contains("округление"));
    assert_issue(&report, Severity::Error, Some(11), Some(21), &message);

    doc.bed_mm[0] = 20.376;
    assert!(!inspect(&doc, Target::Grbl).blocked());
    assert!(grbl(&doc).unwrap().contains("G1 X20.376 Y10"));
}

#[test]
fn mismatched_saved_target_warns_without_blocking_a_supported_target() {
    let mut doc = vector_job();
    doc.machine_target = Some("ruida".into());
    let report = inspect(&doc, Target::Grbl);
    assert!(!report.blocked(), "{report:?}");
    assert_issue(
        &report,
        Severity::Warning,
        None,
        None,
        "В документе выбран контроллер Ruida RD. Запрошена проверка для GRBL.",
    );
    assert_eq!(report.issues.len(), 1);
    assert!(grbl(&doc).is_ok());

    doc.machine_target = Some("grbl".into());
    assert!(inspect(&doc, Target::Grbl).issues.is_empty());
    let report = inspect(&doc, Target::Ruida);
    assert_issue(
        &report,
        Severity::Warning,
        None,
        None,
        "В документе выбран контроллер GRBL. Запрошена проверка для Ruida RD.",
    );
    assert_eq!(report.blocked(), !cfg!(feature = "ruida"));
}

#[cfg(feature = "ruida")]
#[test]
fn ruida_limits_active_layers_and_keeps_operation_ids() {
    use photon_cam::ruida::export_rd;

    let mut doc = vector_job();
    doc.operations = (21..=53)
        .map(|id| Operation {
            id,
            enabled: id != 26,
            ..doc.operations[0].clone()
        })
        .collect();
    assert!(!inspect(&doc, Target::Ruida).blocked());
    assert!(export_rd(&doc).is_ok());

    doc.operations[5].enabled = true;
    let report = inspect(&doc, Target::Ruida);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(11), Some(53), "32");
    assert!(export_rd(&doc).is_err());
    assert!(!inspect(&doc, Target::Grbl).blocked());
    assert!(grbl(&doc).is_ok());
}

#[cfg(feature = "ruida")]
#[test]
fn ruida_checks_machine_coordinates_and_its_own_power_scale() {
    use photon_cam::ruida::export_rd;

    let mut doc = vector_job();
    doc.objects[0].size[0] = 0.0002;
    let report = inspect(&doc, Target::Ruida);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(11), Some(21), "1 мкм");
    assert!(export_rd(&doc).is_err());

    doc.bed_mm[0] = 20.3758;
    doc.objects[0].size[0] = doc.bed_mm[0] - doc.objects[0].origin[0];
    let report = inspect(&doc, Target::Ruida);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(11), Some(21), "границу");
    assert!(export_rd(&doc).is_err());

    doc.objects[0].size[0] = 10.0;
    doc.s_max = 1_000_000;
    doc.operations[0].power_pct = 0.001;
    let report = inspect(&doc, Target::Ruida);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, Some(11), Some(21), "ненулевым");
    assert!(export_rd(&doc).is_err());
    assert!(!inspect(&doc, Target::Grbl).blocked());
    assert!(grbl(&doc).is_ok());
}

#[cfg(not(feature = "ruida"))]
#[test]
fn ruida_without_feature_is_explicitly_unsupported() {
    let doc = vector_job();
    let report = inspect(&doc, Target::Ruida);
    assert!(report.blocked());
    assert_issue(&report, Severity::Error, None, None, "не поддерживается");
    assert!(!inspect(&doc, Target::Grbl).blocked());
}
