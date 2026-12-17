## #7166 - New projects save as `.cc`; `.camproj` still opens

**What was decided.** One place names the project extensions:
`camcraft_app::project::extension` (`EXTENSION = "cc"`,
`LEGACY_EXTENSION = "camproj"`). Open (the dialog filter, the command-line
file argument, the example folder list, `camcraft-cli process`) accepts both
names in any case. A plain Save of an opened file keeps the name that the
user opened, also an old `.camproj` name. Save As offers the same stem with
`.cc` (`job.camproj` offers `job.cc`; no name offers `untitled.cc`), in the
native dialog and in the browser build. A name typed in the native Save As
dialog without an extension gets `.cc`. The file content does not change.

**Why.** The issue names this as the recommended option for an opened
`.camproj` file: keep the old name for a plain Save, offer `.cc` in Save As.
A plain Save that renamed the file would leave the old file behind and
surprise the user.

**Considered and dropped.**
- Renaming the shipped example and catalog projects to `.cc`: the issue
  keeps the format and the files; the packaging workflows and the site pages
  name those files, and they still open. They can move in a later PR.
- An extension check on the MCP `save_project` path: the MCP path is the
  agent's own choice, as before; the tool description now names `.cc`.
- File type registration on macOS, Windows and Linux: none exists today
  (#6106, #6109 are open). When it lands it registers both extensions.
- A drop of a project file on the window: drops take models only today; no
  change.

**Cost to change later.** Small: the constants and two helpers
(`save_as_name`, `with_default_extension`) are in one module; the dialogs,
the launch check and the CLI read them.
