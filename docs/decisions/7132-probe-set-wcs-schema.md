## #7132 - Probe `set_wcs`: state it in the schema, keep the G54 default

**Decided.** The default of a new Probe operation stays `set_wcs: 0`
(write G54 from the found position). The MCP surface now states it:
`list_operation_types` gives `set_wcs` a description (0..5 = G54..G59 as a
G10 work-offset set, the default 0 moves G54, `null` = measure only and how
to send it), `"nullable": true` and `"range": {min 0, max 5, unit "slot"}`.
The catalog note defines `"nullable"`. The sibling `size` gets a
description of its 0 (skip that axis). The command door (params patch)
refuses a `set_wcs` that is neither 0..5 nor null - `-1`, `6`, `2.5` - with
our own text that names `null` for measure only, in place of serde's
"invalid value: integer `-1`, expected u8" and the vague "operation
parameters are not usable" for `6`. `null` stays the one spelling of
measure only; `-1` is not accepted.

**Why.** The issue's "Done means" asks that the field says what it does
and how to measure only, and that the default is stated and tested. This
change meets that without changing what any project posts. Changing the
default to measure-only would change the program of every new Probe op
(an `M0` stop in place of a G10 set) in the UI quick-add, MCP and the
seed chain (`retype_params` too), and the pins that rely on it
(`probe_op.rs` expects `G10 L20 P1`). It does not change saved projects
(the DTO writes `set_wcs` when it is set, and an absent key loads as
`None`), but it is a behaviour change of the post for an effort:high P3
schema issue. The current default is a choice the user sees now; it is
not silent.

**Dropped.** (1) Measure-only as the new default: recorded above as the
follow-up the maintainer can order; the cost is the seed in
`operation/kinds.rs` (`seed_probe`), the pins that expect the G10, the
UI text and the site guide. (2) Accept `-1` as a second spelling of
`null`: it would add a second word for one meaning on the MCP surface
and in project files; the post protocol's -1 stays internal. (3) Mark
`set_wcs` `"optional": true`: the catalog note defines `optional` as
"absent from the defaults", which `set_wcs` is not; `nullable` says the
true thing.

**Cost to change later.** The default: one seed line plus the pins that
post a new Probe op. The schema text: one constant in
`crates/app/src/mcp/probe_fields.rs`.
