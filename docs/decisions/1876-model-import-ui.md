## #1876 - Model > Import wording, the cadmpeg path row and the browser refusal

**What was decided.**

- The Model door speaks of importing:
  - The ribbon tip reads "Import a model".
  - The viewport drop hint reads "Drop to import model".
  - The Model recent list's dialog row reads "Import…".
  - The Project list keeps "Browse…", and the ribbon button keeps its label "Model": the maintainer asked for an import feature *under* Model.
  - The dialog filter keeps its name "Mesh", because no line of the issue asks to change it.
- The model files of a build come from one place, `crates/ui/src/model_files.rs`:
  - On the desktop: today's list followed by `camcraft_app`'s shared qualified table (`import::native::QUALIFIED`).
  - In the browser: today's list (stl, obj, step, stp), never extended.
  - The Model dialog, a viewport drop and a file named on the command line read it.
  - Recent re-import already goes through `ImportModel::within_in` on the import worker. No second pipeline was made.
- `QUALIFIED` stays empty until #1875 qualifies a format. Until then no native format becomes importable. The dialog, drop, recent and browser guards are wiring only.
- Settings > Tools and import has a "cadmpeg program" row (desktop only).
  - `prefs.json` is its one record, because the converter reads it there. The setter is read-merge-write and keeps the other keys. No `State` field mirrors it.
  - A path is kept only if the converter's own check passes (`cadmpeg::runnable`): a regular file, symlinks followed, and on Unix an execute bit.
  - The one stricter rule is that the path must be absolute ("the cadmpeg path must be absolute"). The converter would read a relative path against the working folder of each launch.
  - A refused path is named on the status line and changes nothing.
- "Reset to defaults" in Tools and import does **not** clear `cadmpeg_path`. It still restores only "Import tool holders". Clearing the field restores the default, which is a PATH search.
- The refusal of a qualified native file without a file on disk is split by target:
  - In the browser (`wasm32`) it reads "Not available in the browser: importing .<ext> requires the desktop app with cadmpeg. Export to STEP first." This covers `ImportModel::from_bytes`, the browser pick and a browser drop.
  - On the desktop, bytes in hand keep the desktop text ("…needs the desktop app with cadmpeg and a file on disk…").
  - An unqualified native extension (IGES, `.prt` and the others) keeps its refusal by name (`UnsupportedType`) everywhere. cadmpeg would not import it either.

**Why.** The issue and the maintainer's comment ask for "import", not "load" or "open". The record of a per-user setting is the file that its reader reads. A browser message must not reach a desktop user.

**Dropped.**
- Renaming the ribbon button to "Import". It would move many tests and the Model door that the maintainer named.
- A `State` field for the path. `state.rs` is over the 400-line law, and a second record could drift from the file.
- Letting Reset clear the path. That would change what an existing button does.

**Cost to change later.**
- Small. Once #1875 qualifies a format, the UI follows with no change here.
- The browser text sits in one function (`native::browser_refusal_text`).
