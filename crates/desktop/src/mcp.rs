//! Offline context snapshots from the CamCraft GPUI brief and the public MCP stdio specification.
mod protocol;

use serde::{Deserialize, Serialize};
use std::{
    io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const FORMAT: &str = "camcraft-gpui-snapshot/1";
const MAX_BYTES: usize = 32 * 1024;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Process {
    Mill,
    Turn,
    Laser,
    View,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Parameter {
    pub name: String,
    pub value: String,
}

// The preview and export use the same allowlist. Never serialize a project, a UI
// object, a file-dialog result, or the application's general-purpose notices.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Report {
    pub document: String,
    pub dirty: bool,
    pub process: Process,
    pub selection: String,
    pub parameters: Vec<Parameter>,
    pub post: String,
    pub warnings: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    format: String,
    captured_unix_s: u64,
    context: Report,
}

impl Report {
    pub(crate) fn new(process: Process, document: String, dirty: bool) -> Self {
        Self {
            document,
            dirty,
            process,
            selection: String::new(),
            parameters: Vec::new(),
            post: String::new(),
            warnings: Vec::new(),
        }
    }

    pub(crate) fn parameter(&mut self, name: &str, value: impl Into<String>) {
        self.parameters.push(Parameter {
            name: name.into(),
            value: value.into(),
        });
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if !text(&self.document, 512) || self.document.contains(['/', '\n']) {
            return Err("Для снимка нужно короткое имя документа без пути.".into());
        }
        if !text(&self.selection, 4096)
            || !text(&self.post, 2048)
            || self.parameters.len() > 16
            || self.parameters.iter().any(|p| {
                !text(&p.name, 128) || p.name.contains(['/', '\n']) || !text(&p.value, 4096)
            })
            || self.warnings.len() > 16
            || self.warnings.iter().any(|s| !text(s, 2048))
        {
            return Err("В контексте есть пустое поле, путь или недопустимый текст.".into());
        }
        Ok(())
    }

    // Freeze the current selection before opening the native save dialog.
    pub(crate) fn into_bytes(self) -> Result<Vec<u8>, String> {
        self.validate()?;
        let captured_unix_s = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "Проверьте системное время.")?
            .as_secs();
        let bytes = serde_json::to_vec_pretty(&Snapshot {
            format: FORMAT.into(),
            captured_unix_s,
            context: self,
        })
        .map_err(|_| "Не удалось подготовить снимок MCP.")?;
        if bytes.len() > MAX_BYTES {
            return Err("Снимок MCP превышает 32 КиБ.".into());
        }
        Ok(bytes)
    }
}

fn unsafe_character(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn text(s: &str, limit: usize) -> bool {
    // Units such as mm/min are legitimate. Do not pass through path prefixes,
    // URLs, terminal control characters or bidirectional overrides from labels.
    s.len() <= limit
        && !s.trim().is_empty()
        && !s.contains('\\')
        && !s.contains(":/")
        && !s.contains("./")
        && !s.contains("~/")
        && !s.chars().any(|c| c != '\n' && unsafe_character(c))
        && !s
            .split_whitespace()
            .any(|word| (word.starts_with('/') && word.len() > 1) || word.matches('/').count() > 1)
}

// Display only in the local UI. Neither this command nor its argument goes in the snapshot.
pub(crate) fn launch_command(path: &Path) -> Result<String, String> {
    if !path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        return Err("Укажите расширение .json.".into());
    }
    let path = path
        .to_str()
        .filter(|s| !s.chars().any(unsafe_character))
        .ok_or("Для команды MCP нужен путь в UTF-8 без управляющих символов.")?;
    Ok(format!(
        "camcraft-gpui --mcp-context '{}'",
        path.replace('\'', "'\\''")
    ))
}

fn decode(bytes: &[u8]) -> Result<serde_json::Value, String> {
    if bytes.len() > MAX_BYTES {
        return Err("Снимок MCP превышает 32 КиБ.".into());
    }
    let snapshot: Snapshot =
        serde_json::from_slice(bytes).map_err(|_| "Неверный формат снимка MCP.")?;
    if snapshot.format != FORMAT {
        return Err("Неподдерживаемая версия снимка MCP.".into());
    }
    snapshot.context.validate()?;
    // Serde can also deserialize structs from positional arrays. Only accept
    // the named JSON objects that the snapshot exporter actually emits.
    let value = serde_json::to_value(snapshot).map_err(|_| "Не удалось прочитать контекст MCP.")?;
    if !serde_json::from_slice::<serde_json::Value>(bytes).is_ok_and(|input| input == value) {
        return Err("Ожидались именованные поля снимка MCP.".into());
    }
    Ok(value)
}

/// Read exactly one explicitly supplied local snapshot, once. The protocol
/// receives only the validated data, not a path or a handle to the desktop.
pub fn serve(path: &Path) -> Result<(), String> {
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err("Укажите обычный файл снимка MCP, не ссылку или устройство.".into());
    }
    let bytes = photon_cam::io::read_bounded(path, MAX_BYTES)
        .map_err(|_| "Не удалось прочитать снимок MCP. Предел — 32 КиБ.")?;
    let snapshot = decode(&bytes)?;
    protocol::run(io::stdin().lock(), io::stdout().lock(), snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn example() -> Report {
        let mut report = Report::new(Process::Mill, "Плита".into(), true);
        report.selection = "Тело 1 · грань 3".into();
        report.parameter("Подача", "240 мм/мин");
        report.post = "Только просмотр".into();
        report.warnings.push("Проходы не построены".into());
        report
    }

    #[test]
    fn explicit_context_round_trips_without_project_state() {
        let value = decode(&example().into_bytes().unwrap()).unwrap();
        assert_eq!(value["format"], FORMAT);
        assert!(value["captured_unix_s"].is_u64());
        assert_eq!(value["context"]["process"], "mill");
        assert_eq!(value["context"]["parameters"][0]["value"], "240 мм/мин");
        assert_eq!(value["context"]["warnings"][0], "Проходы не построены");
        assert!(value["context"].get("source").is_none());
    }

    #[test]
    fn rejects_unknown_fields_versions_processes_and_oversized_payloads() {
        let original = decode(&example().into_bytes().unwrap()).unwrap();
        for (pointer, replacement) in [
            ("/format", json!("camcraft-gpui-snapshot/2")),
            ("/context/process", json!("other")),
            ("/context/parameters/0", json!(["Подача", "240 мм/мин"])),
            ("/context/document", json!("/some/path")),
            ("/context/selection", json!("a".repeat(4097))),
            ("/context/warnings", json!(vec!["!"; 17])),
        ] {
            let mut value = original.clone();
            *value.pointer_mut(pointer).unwrap() = replacement;
            assert!(decode(&serde_json::to_vec(&value).unwrap()).is_err());
        }
        let mut value = original;
        value["context"]["parameters"][0]["path"] = json!("anything");
        assert!(decode(&serde_json::to_vec(&value).unwrap()).is_err());
        assert!(decode(&vec![b' '; MAX_BYTES + 1]).is_err());
    }

    #[test]
    fn unsafe_display_text_cannot_be_exported() {
        for value in [
            "",
            "a\u{1b}b",
            "a\u{202e}b",
            "x /home/private",
            "C:\\x",
            "https://x",
        ] {
            let mut report = example();
            report.selection = value.into();
            assert!(report.into_bytes().is_err());
        }
    }

    #[test]
    fn command_keeps_the_chosen_snapshot_as_one_shell_argument() {
        assert_eq!(
            launch_command(Path::new("/tmp/ось 'A' $x.json")).unwrap(),
            r"camcraft-gpui --mcp-context '/tmp/ось '\''A'\'' $x.json'"
        );
        assert!(launch_command(Path::new("other.nc")).is_err());
        assert!(launch_command(Path::new("a\nb.json")).is_err());
        assert!(launch_command(Path::new("a\u{202e}b.json")).is_err());
    }
}
