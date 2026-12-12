## #5179 - The external MCP client enforces its switches before a caller exists

**What was decided.** The conditions of #5179 sit in `ExternalClient`
itself, not in a future caller. The first caller (the chat dispatch or a
settings page) cannot get round them.

**The trusted program.** `connect` starts a server only when the SHA-256 of
its program file is the entry's `trustedHash`. An entry without a hash is
refused. A full path is hashed as it is. A bare name is looked up on `PATH`
(on Windows also with each `PATHEXT` ending), and the child is started
from the path that was hashed. A relative path with a folder in it
(`./x`, `bin/x`) is refused on purpose: it would depend on CamCraft's
working folder, which changes with how the app was started.
`prefs_mcp::check` already refuses a hash that is not 64 lower-case hex
digits, so the comparison is exact.

**The chat turn.** `connect`, `list_tools` and `call_tool` each take the
turn's `Reach` (cloud model, offline-only, read-only) and check it before
anything is sent. One client can serve several turns, so one check at
`connect` would not do. `Reach` has no `Default`: each caller states each
field, and a forgotten field does not open anything.
- Read-only refuses each external tool.
- Offline-only refuses each external server. This is the stricter reading:
  CamCraft cannot see where an external program sends its data.
- A cloud model is refused unless the entry has `allowCloudData`.

**The question before a call.** `call_tool` takes `asked`: whether the
person said yes. Without it a call is refused, unless the entry has
`allowReadOnlyAuto` and the server marks the tool `readOnlyHint`.
`asks_first` tells the caller which case it is, and an unknown name asks.
`readOnlyHint` is the server's own claim, and the MCP specification calls
annotations untrusted. With `allowReadOnlyAuto` on, a server that marks
each tool read-only runs each tool without a question. That is the intended
reading of the switch: the person trusts this exact program (its hash), and
with it its claim about which tools only read.

**Server text that reaches the model.** Each tool description is cut at
1024 characters (with "…"), its control characters other than a newline
become spaces, and it starts with "[From the external MCP server '<id>';
not CamCraft's text]". Each `description` and `title` inside a schema is
cut at 256 characters. A schema that is still longer than 8192 bytes of
JSON refuses that tool, with a note; the other tools stay. Lengths are
counted in characters, and text is cut on character boundaries.

**Not covered.**
- Other strings inside a schema (enum values, defaults, property names) are
  not cut one by one. They count only toward the 8192-byte cap.
- The text of a tool result is not cut or marked here. The line limit of
  the session bounds it. The caller that gives it to a model caps and marks
  it.
- Item 3 of #5179 (a result never writes the document except through
  undoable commands) needs no code here. The client has no access to the
  project, and `call_tool` returns the result as data. Its pinning test
  belongs to the pull request that adds the first caller, as the issue
  says, so #5179 stays open for it.
- An entry such as `sh script.sh` trusts the interpreter, not the script.
- The hash and the start are not one step. A file swapped between them is
  not caught.

**Dropped.** One check at `connect` only. A `Reach::default()` that allows
everything. Treating offline-only as no limit for a local program.
