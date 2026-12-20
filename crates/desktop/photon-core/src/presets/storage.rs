use super::{LIBRARY_FORMAT, LIBRARY_VERSION, Library, Preset};
use crate::io::{atomic_write, read_bounded, read_bounded_handle};
use crate::model::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const MAX_LIBRARY_BYTES: usize = 4 << 20;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LibraryFile {
    format: String,
    version: u32,
    presets: Vec<Preset>,
}

impl Library {
    pub fn from_json(data: &[u8]) -> Result<Self> {
        if data.len() > MAX_LIBRARY_BYTES {
            return Err(Error::Limit("размера файла библиотеки (4 МиБ)"));
        }
        let file: LibraryFile = serde_json::from_slice(data)
            .map_err(|e| Error::Format(format!("файл библиотеки режимов: {e}")))?;
        if file.format != LIBRARY_FORMAT || file.version != LIBRARY_VERSION {
            return Err(Error::Format(format!(
                "неподдерживаемый формат библиотеки: {} v{}",
                file.format, file.version,
            )));
        }
        let library = Self {
            presets: file.presets,
        };
        library.validate()?;
        Ok(library)
    }

    pub fn to_json(&self) -> Result<Vec<u8>> {
        #[derive(Serialize)]
        struct LibraryRef<'a> {
            format: &'static str,
            version: u32,
            presets: &'a [Preset],
        }
        self.validate()?;
        let data = serde_json::to_vec_pretty(&LibraryRef {
            format: LIBRARY_FORMAT,
            version: LIBRARY_VERSION,
            presets: &self.presets,
        })
        .map_err(|e| Error::Format(e.to_string()))?;
        if data.len() > MAX_LIBRARY_BYTES {
            return Err(Error::Limit("размера файла библиотеки (4 МиБ)"));
        }
        Ok(data)
    }

    pub fn import_json(path: &Path) -> Result<Self> {
        check_json_path(path)?;
        if !std::fs::metadata(path)
            .map_err(|error| io_error(path, error))?
            .is_file()
        {
            return Err(Error::BadPath(format!(
                "{}: не обычный файл",
                path.display()
            )));
        }
        Self::from_json(&read_bounded(path, MAX_LIBRARY_BYTES)?)
    }

    pub fn export_json(&self, path: &Path) -> Result<()> {
        check_json_path(path)?;
        write_noclobber(path, &self.to_json()?)
    }
}

#[derive(Clone, Debug)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Отсутствие файла отличается от пустого файла формата и от ошибки чтения.
    pub fn load(&self) -> Result<Option<Library>> {
        if !regular_file_exists(&self.path)? {
            return Ok(None);
        }
        let file = File::open(&self.path).map_err(|e| io_error(&self.path, e))?;
        let data = read_bounded_handle(file, &self.path, MAX_LIBRARY_BYTES)?;
        Library::from_json(&data).map(Some)
    }

    /// Блокировка соседнего файла сериализует изменения из разных окон и
    /// процессов. Основной файл перечитывается под блокировкой до правки.
    pub fn update<T>(
        &self,
        change: impl FnOnce(&mut Library) -> Result<T>,
    ) -> Result<(Library, T)> {
        let dir = parent(&self.path);
        std::fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
        let filename = self
            .path
            .file_name()
            .ok_or_else(|| Error::BadPath(self.path.display().to_string()))?;
        let mut lock_name = filename.to_os_string();
        lock_name.push(".lock");
        let lock_path = dir.join(lock_name);
        regular_file_exists(&lock_path)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|e| io_error(&lock_path, e))?;
        lock.try_lock()
            .map_err(|e| Error::Io(format!("блокировка библиотеки: {e}")))?;

        let current = self.load()?;
        let mut next = current.clone().unwrap_or_default();
        let result = change(&mut next)?;
        if current.as_ref() == Some(&next) || current.is_none() && next.entries().is_empty() {
            return Ok((next, result));
        }
        let data = next.to_json()?;
        if current.is_some() {
            atomic_write(&dir.join(filename), &data)?;
        } else {
            write_noclobber(&self.path, &data)?;
        }
        Ok((next, result))
    }
}

fn check_json_path(path: &Path) -> Result<()> {
    if !path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        return Err(Error::BadPath(
            "для библиотеки режимов нужен файл .json".into(),
        ));
    }
    Ok(())
}

fn regular_file_exists(path: &Path) -> Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(true),
        Ok(_) => Err(Error::BadPath(format!(
            "{}: не обычный файл",
            path.display()
        ))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_error(path, e)),
    }
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

fn io_error(path: &Path, error: std::io::Error) -> Error {
    Error::Io(format!("{}: {error}", path.display()))
}

fn write_noclobber(path: &Path, data: &[u8]) -> Result<()> {
    let dir = parent(path);
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| io_error(dir, e))?;
    temp.write_all(data)
        .and_then(|()| temp.as_file().sync_all())
        .map_err(|e| io_error(path, e))?;
    temp.persist_noclobber(path).map_err(|e| {
        if e.error.kind() == ErrorKind::AlreadyExists {
            Error::AlreadyExists(path.display().to_string())
        } else {
            io_error(path, e.error)
        }
    })?;
    Ok(())
}
