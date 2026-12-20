//! Ввод/вывод: собственный документ `.photon` (компактный JSON,
//! версионируемый), ограниченный импорт векторного SVG и растрового PNG.
//!
//! Собственный документ — источник истины. Импорт геометрии не является
//! импортом проекта MeerK40t или чужого файла операций.
//!
//! Запись атомарна: `NamedTempFile` в том же каталоге, sync, затем
//! `persist`/`persist_noclobber` — без проверки-с-последующим-rename
//! (гонки не приводят к перезаписи чужого файла).

pub mod png;
pub mod svg;

use crate::model::*;
use std::io::Write;
use std::path::Path;

/// Чтение файла с ограничением: обычный файл, размер проверяется до чтения,
/// чтение ограничено `limit+1` байтом — переполнение означает отказ.
pub fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let file =
        std::fs::File::open(path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    read_bounded_handle(file, path, limit)
}

/// То же для уже открытого дескриптора: проверяется сам открытый файл.
pub fn read_bounded_handle(file: std::fs::File, path: &Path, limit: usize) -> Result<Vec<u8>> {
    use std::io::Read;
    let meta = file
        .metadata()
        .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    if !meta.is_file() {
        return Err(Error::BadPath(format!(
            "{}: не обычный файл",
            path.display()
        )));
    }
    if meta.len() as usize > limit {
        return Err(Error::Limit("размера входного файла"));
    }
    let mut buf = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    if buf.len() > limit {
        return Err(Error::Limit("размера входного файла"));
    }
    Ok(buf)
}

/// Писатель с подсчётом байт и отказом при переполнении лимита.
struct CountingWriter<W: Write> {
    inner: W,
    written: usize,
    limit: usize,
}

impl<W: Write> Write for CountingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.written + buf.len() > self.limit {
            return Err(std::io::Error::new(
                std::io::ErrorKind::FileTooLarge,
                "документ превышает предел размера",
            ));
        }
        let n = self.inner.write(buf)?;
        self.written += n;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn write_atomic(
    path: &Path,
    noclobber: bool,
    write: impl FnOnce(&mut tempfile::NamedTempFile) -> Result<()>,
) -> Result<()> {
    let dir = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)
        .map_err(|e| Error::Io(format!("временный файл: {e}")))?;
    write(&mut tmp)?;
    tmp.as_file()
        .sync_all()
        .map_err(|e| Error::Io(format!("sync: {e}")))?;
    let res = if noclobber {
        tmp.persist_noclobber(path)
    } else {
        tmp.persist(path)
    };
    res.map(|_| ())
        .map_err(|e: tempfile::PersistError| match e.error.kind() {
            std::io::ErrorKind::AlreadyExists => Error::AlreadyExists(path.display().to_string()),
            _ => Error::Io(format!("{}: {}", path.display(), e.error)),
        })
}

fn write_project(doc: &Document, path: &Path, noclobber: bool) -> Result<()> {
    validate(doc)?;
    write_atomic(path, noclobber, |tmp| {
        let writer = CountingWriter {
            inner: tmp,
            written: 0,
            limit: MAX_PROJECT_BYTES,
        };
        let mut buffered = std::io::BufWriter::new(writer);
        if serde_json::to_writer(&mut buffered, doc).is_err() || buffered.flush().is_err() {
            return Err(Error::Limit("размера документа (96 МиБ) при записи"));
        }
        Ok(())
    })
}

fn write_bytes(path: &Path, data: &[u8], noclobber: bool) -> Result<()> {
    write_atomic(path, noclobber, |tmp| {
        tmp.write_all(data)
            .map_err(|e| Error::Io(format!("{}: {e}", path.display())))
    })
}

/// Атомарная запись произвольных данных с заменой существующего файла.
pub fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    write_bytes(path, data, false)
}

/// Атомарная запись нового файла. Занятый путь возвращает `Error::AlreadyExists`.
pub fn atomic_write_noclobber(path: &Path, data: &[u8]) -> Result<()> {
    write_bytes(path, data, true)
}

/// Сохранение документа компактным JSON с атомарной заменой.
pub fn save_document(doc: &Document, path: &Path) -> Result<()> {
    write_project(doc, path, false)
}

/// Сохранение без перезаписи: существующий файл — AlreadyExists.
pub fn save_document_noclobber(doc: &Document, path: &Path) -> Result<()> {
    write_project(doc, path, true)
}

/// Загрузка документа из байт с валидацией.
pub fn load_document_bytes(data: &[u8]) -> Result<Document> {
    if data.len() > MAX_PROJECT_BYTES {
        return Err(Error::Limit("размера документа (96 МиБ)"));
    }
    let doc: Document = serde_json::from_slice(data)
        .map_err(|e| Error::Format(format!("документ .photon: {e}")))?;
    validate(&doc)?;
    Ok(doc)
}

pub fn load_document(path: &Path) -> Result<Document> {
    let data = read_bounded(path, MAX_PROJECT_BYTES)?;
    load_document_bytes(&data)
}

/// Загрузка из уже открытого дескриптора (проверка самого файла).
pub fn load_document_handle(file: std::fs::File, path: &Path) -> Result<Document> {
    let data = read_bounded_handle(file, path, MAX_PROJECT_BYTES)?;
    load_document_bytes(&data)
}
