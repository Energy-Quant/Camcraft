## #5828 - Warn on a long boring-bar overhang ratio or a short in-bore grip

**Decided unattended by the worker**, for the maintainer to confirm at the merge:

- **Non-blocking warnings only.** `camcraft_tools::lathe_assembly::seat_warnings` checks each resolved bore seat with a known positive round/Weldon shank diameter `D` and emits advisory warnings when:
  - `overhang_mm / D > 4.0` (standard steel boring-bar overhang limit: `4 x D`), or
  - `in_bore_mm / D < 3.0` (minimum recommended clamping length in the bore: `3 x D`).
- **Surfaces.**
  - MCP `get_tool_assembly` / `set_tool_assembly`: adds `"warnings": [...]` to each `lathe.seats[]` entry when non-empty (omitted when inside limits).
  - Tool library UI (`stack::values_row`): renders a warning label in `theme.warn_ink` for the innermost bore seat when non-empty.
- **No refusals, no NC or clearance change.** Neither the resolver nor any post or clearance band refuses on these thresholds.

**Public sources.** General metalcutting and boring-bar clamping guidelines from Sandvik Coromant (*Metalcutting Technical Guide* — Internal Turning: standard steel bar overhang up to 4×D, minimum 3×D–4×D clamping length) and Kennametal (*Turning Tooling* boring-bar clamping guidelines).

**Cost to change later.** Two constants (`MAX_OVERHANG_RATIO`, `MIN_GRIP_RATIO`) in `crates/tools/src/lathe_assembly_overhang.rs`.
