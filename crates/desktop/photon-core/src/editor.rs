//! Редактор: транзакции, валидация каждой правки, ограниченная история
//! отмены. Любая транзакция либо завершается валидным документом, либо
//! отвергается атомарно — состояние не меняется вообще.

use crate::model::*;
use crate::plan::{MatrixSpec, generate_matrix};
use crate::presets::Application;
use std::path::PathBuf;

pub struct Editor {
    pub doc: Document,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    undo: Vec<Document>,
    redo: Vec<Document>,
}

impl Default for Editor {
    fn default() -> Self {
        Editor::new(Document::new("Без названия"))
    }
}

impl Editor {
    pub fn new(doc: Document) -> Self {
        Editor {
            doc,
            path: None,
            dirty: false,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Атомарная транзакция: мутация применяется к копии, результат
    /// валидируется; при ошибке состояние не меняется.
    pub fn apply(&mut self, f: impl FnOnce(&mut Document) -> Result<()>) -> Result<()> {
        let mut work = self.doc.clone();
        f(&mut work)?;
        validate(&work)?;
        let prev = std::mem::replace(&mut self.doc, work);
        self.undo.push(prev);
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
        Ok(())
    }

    /// Замена документа целиком (загрузка/создание) — история сбрасывается.
    pub fn replace(&mut self, doc: Document, path: Option<PathBuf>) {
        self.doc = doc;
        self.path = path;
        self.dirty = false;
        self.undo.clear();
        self.redo.clear();
    }

    /// Откат одной транзакции. Текущее состояние уходит в redo.
    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo.pop() {
            let cur = std::mem::replace(&mut self.doc, prev);
            self.redo.push(cur);
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo.pop() {
            let cur = std::mem::replace(&mut self.doc, next);
            self.undo.push(cur);
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Группировка перетаскивания в одну отменяемую правку: вызывать
    /// снимком до начала перетаскивания, когда текущий документ уже валиден.
    pub fn commit_drag(&mut self, before: Document) {
        self.undo.push(before);
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
    }

    pub fn next_id(&self) -> u64 {
        self.doc.next_id()
    }

    /// Копирует подтверждённые параметры и сведения об их источнике за одну
    /// правку. Если цель или профиль изменились, нужен новый просмотр.
    pub fn apply_preset(&mut self, application: &Application) -> Result<()> {
        let before = &application.before;
        let index = self
            .doc
            .operations
            .iter()
            .position(|op| op.id == before.id)
            .ok_or(Error::BadId(before.id))?;
        if self.doc.operations[index] != *before
            || self.doc.object(before.object_id) != Some(&application.object)
            || self.doc.machine_profile != application.machine_profile
            || self.doc.machine_target != application.machine_target
            || self.doc.bed_mm != application.bed_mm
            || self.doc.s_max != application.s_max
        {
            return Err(Error::Format(
                "операция, объект или профиль изменились; проверьте параметры снова".into(),
            ));
        }
        if application.before == application.after {
            return Ok(());
        }
        self.apply(|doc| {
            doc.operations[index] = application.after.clone();
            Ok(())
        })
    }

    /// Удаление объекта вместе со всеми его операциями.
    pub fn delete_object(&mut self, id: u64) -> Result<()> {
        if self.doc.object(id).is_none() {
            return Err(Error::BadId(id));
        }
        self.apply(|doc| {
            doc.objects.retain(|o| o.id != id);
            doc.operations.retain(|op| op.object_id != id);
            Ok(())
        })
    }

    /// Удаление отдельной операции (отменяемо).
    pub fn delete_operation(&mut self, id: u64) -> Result<()> {
        if !self.doc.operations.iter().any(|op| op.id == id) {
            return Err(Error::BadId(id));
        }
        self.apply(|doc| {
            doc.operations.retain(|op| op.id != id);
            Ok(())
        })
    }

    /// Дублирование объекта: клонируются и операции со ссылкой на клон,
    /// порядок операций сохраняется.
    pub fn duplicate_object(&mut self, id: u64) -> Result<u64> {
        let src = self.doc.object(id).cloned().ok_or(Error::BadId(id))?;
        let mut new_obj_id = 0;
        self.apply(|doc| {
            let mut next = doc.next_id();
            new_obj_id = next;
            next += 1;
            let mut clone = src.clone();
            clone.id = new_obj_id;
            clone.name = format!("{} (копия)", src.name);
            // сдвиг копии, если помещается; иначе то же место
            let dx = 5.0_f64
                .min(doc.bed_mm[0] - (src.origin[0] + src.size[0]))
                .max(0.0);
            let dy = 5.0_f64
                .min(doc.bed_mm[1] - (src.origin[1] + src.size[1]))
                .max(0.0);
            clone.origin[0] += dx;
            clone.origin[1] += dy;
            let insert_at = doc
                .objects
                .iter()
                .position(|o| o.id == id)
                .map(|i| i + 1)
                .unwrap_or(doc.objects.len());
            doc.objects.insert(insert_at, clone);
            // клонирование операций с сохранением взаимного порядка
            let mut new_ops = Vec::new();
            for op in doc.operations.iter().filter(|op| op.object_id == id) {
                let mut nop = op.clone();
                nop.id = next;
                next += 1;
                nop.object_id = new_obj_id;
                new_ops.push(nop);
            }
            // вставляем клоны сразу после последней операции источника
            let pos = doc
                .operations
                .iter()
                .rposition(|op| op.object_id == id)
                .map(|i| i + 1)
                .unwrap_or(doc.operations.len());
            for (k, nop) in new_ops.into_iter().enumerate() {
                doc.operations.insert(pos + k, nop);
            }
            Ok(())
        })?;
        Ok(new_obj_id)
    }

    /// Перемещение операции вверх/вниз по явному порядку (dir = -1/1).
    /// На краю порядка — бездействие без лишней записи в истории.
    pub fn reorder_operation(&mut self, op_id: u64, dir: i32) -> Result<()> {
        let Some(i) = self.doc.operations.iter().position(|op| op.id == op_id) else {
            return Err(Error::BadId(op_id));
        };
        let j = i as i32 + dir;
        if j < 0 || j >= self.doc.operations.len() as i32 {
            return Ok(());
        }
        self.apply(|doc| {
            doc.operations.swap(i, j as usize);
            Ok(())
        })
    }

    /// Профиль стола/контроллера как одна валидируемая транзакция.
    /// Только документные поля: имя, размер стола и s_max ($30). Photon
    /// ничего не записывает в устройство; $32=1 проверяет оператор.
    pub fn set_profile(
        &mut self,
        name: Option<String>,
        bed_mm: Option<[f64; 2]>,
        s_max: Option<u32>,
    ) -> Result<()> {
        self.apply(|doc| {
            if let Some(n) = &name {
                doc.name = n.clone();
            }
            if let Some(b) = bed_mm {
                doc.bed_mm = b;
            }
            if let Some(s) = s_max {
                doc.s_max = s;
            }
            Ok(())
        })
    }

    /// Матрица испытаний материала как одна отменяемая правка.
    pub fn add_matrix(&mut self, spec: &MatrixSpec) -> Result<usize> {
        let (objects, operations) = generate_matrix(spec, self.doc.next_id(), self.doc.bed_mm)?;
        let n = objects.len();
        self.apply(|doc| {
            if doc.objects.len() + objects.len() > MAX_OBJECTS {
                return Err(Error::Limit("объектов в документе"));
            }
            doc.objects.extend(objects.iter().cloned());
            doc.operations.extend(operations.iter().cloned());
            Ok(())
        })?;
        Ok(n)
    }
}
