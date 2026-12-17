## #3877 - A 3D Pocket re-entry keeps the full-disc gate for tools that do not cut at their centre

**Decided.** `disc_into_solid` in `crates/motion/src/machining3d/reentry.rs`
stays the first gate of a pass restart for each tool, also for a tool that
does not cut at its centre. Where an earlier cut cleared the core under the
tool but not its full disc, such a tool takes a clean helix or ramp when one
fits. When none fits, it still plunges over the cleared core, and a note names
the plunge. The restart is not refused.

**Why.** A cleared core does not prove that the outer disc is clear: the edge
of the tool can still meet uncut stock. A helix or a ramp costs a longer entry
and more air time. It does not cost a program. Issue #3877 records a one-time
probe of 720 cases from the safety review of PR #3857: the gate changed 444 of
the 600 programs that generate from a plunge to a helix or a ramp, and the
count of refusals stayed at 120. That probe is not a test in the repository.

**Pinned by** two tests in `crates/motion/src/machining3d/reentry.rs`:

- `a_non_centre_cutting_restart_over_a_cleared_core_prefers_an_entry`: with
  room, the restart posts its entry moves and no plunge into the material.
- `a_non_centre_cutting_restart_over_a_cleared_core_plunges_without_room`:
  without room, no helix or ramp is posted, the path is not refused, and the
  note names the plunge over the cleared core.

**Dropped.** The straight plunge for such a tool each time its core is cleared
(the first option of #3877). It gives shorter entries, but it plunges where the
outer disc is not proven clear.

**Cost to change.** Small: one condition in `reenter`, in the branch for tools
that do not cut at their centre. The first test above then has to change, and
the posted entries of 3D Pocket programs with such a tool change with it.
