//! Тесты редактора: транзакции, отмена, лимиты, целостность ссылок.

use photon_cam::editor::Editor;
use photon_cam::model::*;
use photon_cam::plan::{MatrixSpec, plan};

fn obj(id: u64) -> Object {
    Object {
        id,
        name: format!("o{id}"),
        origin: [0.0, 0.0],
        size: [10.0, 10.0],
        shape: Shape::Rect,
    }
}

fn editor_with_obj() -> Editor {
    let mut doc = Document::new("t");
    doc.objects.push(obj(1));
    Editor::new(doc)
}

#[test]
fn delete_object_removes_operations() {
    let mut ed = editor_with_obj();
    ed.apply(|doc| {
        doc.operations.push(Operation {
            id: 2,
            object_id: 1,
            mode: Mode::Cut,
            speed_mm_s: 10.0,
            power_pct: 50.0,
            passes: 1,
            spacing_mm: 0.3,
            angle_deg: 0.0,
            enabled: true,
            preset_provenance: None,
        });
        Ok(())
    })
    .unwrap();
    ed.delete_object(1).unwrap();
    assert!(ed.doc.objects.is_empty());
    assert!(
        ed.doc.operations.is_empty(),
        "операции удалены вместе с объектом"
    );
}

#[test]
fn duplicate_clones_operations_preserving_order() {
    let mut ed = editor_with_obj();
    for (id, speed) in [(2, 10.0), (3, 20.0)] {
        ed.apply(|doc| {
            doc.operations.push(Operation {
                id,
                object_id: 1,
                mode: Mode::Engrave,
                speed_mm_s: speed,
                power_pct: 50.0,
                passes: 1,
                spacing_mm: 0.3,
                angle_deg: 0.0,
                enabled: true,
                preset_provenance: None,
            });
            Ok(())
        })
        .unwrap();
    }
    let new_id = ed.duplicate_object(1).unwrap();
    let ops: Vec<u64> = ed
        .doc
        .operations
        .iter()
        .filter(|op| op.object_id == new_id)
        .map(|op| op.speed_mm_s as u64)
        .collect();
    assert_eq!(ops, vec![10, 20], "клоны сохраняют порядок и параметры");
    // исходные операции не тронуты
    assert_eq!(ed.doc.operations.len(), 4);
    assert!(plan(&ed.doc).is_ok());
}

#[test]
fn invalid_transaction_rejected_atomically() {
    let mut ed = editor_with_obj();
    let before = ed.doc.clone();
    // выход за пределы стола
    let res = ed.apply(|doc| {
        doc.objects[0].origin = [10_000.0, 0.0];
        Ok(())
    });
    assert!(res.is_err());
    assert_eq!(ed.doc, before, "документ не изменился");
    assert!(!ed.dirty);
    // висячая ссылка
    let res = ed.apply(|doc| {
        doc.operations.push(Operation {
            id: 9,
            object_id: 999,
            mode: Mode::Cut,
            speed_mm_s: 10.0,
            power_pct: 50.0,
            passes: 1,
            spacing_mm: 0.3,
            angle_deg: 0.0,
            enabled: true,
            preset_provenance: None,
        });
        Ok(())
    });
    assert!(res.is_err());
    assert_eq!(ed.doc, before);
    // несовместимый режим
    let res = ed.apply(|doc| {
        doc.operations.push(Operation {
            id: 9,
            object_id: 1,
            mode: Mode::Raster,
            speed_mm_s: 10.0,
            power_pct: 50.0,
            passes: 1,
            spacing_mm: 0.3,
            angle_deg: 0.0,
            enabled: true,
            preset_provenance: None,
        });
        Ok(())
    });
    assert!(matches!(res, Err(Error::ModeShapeMismatch { .. })));
    assert_eq!(ed.doc, before);
}

#[test]
fn undo_redo_consistency() {
    let mut ed = editor_with_obj();
    let initial = ed.doc.clone();
    ed.apply(|doc| {
        doc.objects[0].origin = [5.0, 5.0];
        Ok(())
    })
    .unwrap();
    ed.apply(|doc| {
        doc.objects[0].origin = [7.0, 7.0];
        Ok(())
    })
    .unwrap();
    assert!(ed.undo());
    assert_eq!(ed.doc.objects[0].origin, [5.0, 5.0]);
    assert!(ed.undo());
    assert_eq!(ed.doc, initial);
    assert!(!ed.undo(), "история исчерпана");
    assert!(ed.redo());
    assert_eq!(ed.doc.objects[0].origin, [5.0, 5.0]);
    assert!(ed.redo());
    assert_eq!(ed.doc.objects[0].origin, [7.0, 7.0]);
    assert!(!ed.redo());
    // новая правка сбрасывает redo
    assert!(ed.undo());
    ed.apply(|doc| {
        doc.objects[0].origin = [1.0, 1.0];
        Ok(())
    })
    .unwrap();
    assert!(!ed.can_redo());
}

#[test]
fn matrix_is_single_undoable_action() {
    let mut ed = editor_with_obj();
    let spec = MatrixSpec {
        origin: [20.0, 20.0],
        cell_mm: 10.0,
        gap_mm: 2.0,
        speeds_mm_s: vec![5.0, 10.0],
        powers_pct: vec![25.0, 50.0],
        mode: Mode::Cut,
    };
    ed.add_matrix(&spec).unwrap();
    assert_eq!(ed.doc.objects.len(), 1 + 4);
    assert!(ed.undo(), "матрица отменяется одним действием");
    assert_eq!(ed.doc.objects.len(), 1);
    assert_eq!(ed.doc.operations.len(), 0);
}

#[test]
fn limits_enforced() {
    // мелкая штриховка большого объекта — отказ по лимиту строк
    let mut ed = editor_with_obj();
    ed.apply(|doc| {
        doc.objects[0].size = [300.0, 200.0];
        doc.operations.push(Operation {
            id: 2,
            object_id: 1,
            mode: Mode::Fill,
            speed_mm_s: 10.0,
            power_pct: 50.0,
            passes: 1,
            spacing_mm: 0.001,
            angle_deg: 0.0,
            enabled: true,
            preset_provenance: None,
        });
        Ok(())
    })
    .unwrap();
    let err = plan(&ed.doc).unwrap_err();
    assert!(matches!(err, Error::Limit(_)), "получили {err}");
}
