# Offline Photon core snapshot

This is a source snapshot of Photon 0.3.0 at commit
`9ef8e1bc5ea64a12035165508e36045b51dd24eb` (MIT; see `LICENSE`). CamCraft
uses it as an in-tree Cargo path dependency, with no Photon checkout or
network access needed.

The following files were imported from that commit:

```text
LICENSE
docs/RUIDA.ru.md
src/demo.rs
src/editor.rs
src/grbl.rs
src/io/mod.rs
src/io/png.rs
src/io/svg.rs
src/model.rs
src/plan.rs
src/preflight.rs
src/presets.rs
src/presets/storage.rs
src/ruida/mod.rs
src/ruida/codec.rs
tests/editor_tests.rs
tests/grbl_export.rs
tests/plan_fill.rs
tests/preflight.rs
```

The four upstream test files live under `tests/offline/` unchanged. The
local `tests/offline/main.rs` groups them into one integration binary. On
refresh, move these four files into that subdirectory again. No tests that
need a Photon CLI, GUI or transport are included.

`Cargo.toml` and `src/lib.rs` are local library packaging. The sole change
to imported Rust code is in `src/ruida/mod.rs`: the transport module and
its operator-control re-export are omitted, and the module docs describe the
offline scope. The upstream operator documentation is retained as reference,
not as a list of embedded features. This snapshot includes no transport,
network code, CLI, MCP server, or Iced GUI.

To update, choose an exact commit in a local Photon checkout. Compare it
with the recorded SHA, review changes to the allowlisted paths, and verify
the license before importing. Use `git archive <sha>` with precisely the
allowlist above into a fresh directory, preserve the upstream license and
source, reapply the documented transport omission and library packaging, and
record the new SHA. Do not edit imported source independently of the snapshot.
