## #7382 - the Settings control "DEBUGGING V2 PATHS"

**Decided.**
- The control is one check box on the Tools and import page of the Settings
  window, after "Regenerate toolpaths when a linked model changes". Off is
  v1 (the old planners, the default), on is v2 (the path kernel). Restore
  page defaults turns it off.
- The choice is a per-user preference: the key `debugV2Paths` of
  `prefs.json`, written only when on. Apply and OK write it, Cancel puts it
  back (the snapshot of #5957).
- The shell puts the choice on its document world as a singleton
  (`operation::planner_choice::PlannerChoice`). It does this at each change
  and at the start of each frame (`State::sync_planner_choice` in
  `drain_actions`), because New and Open replace the world. The project
  reader and writer do not name the singleton, so the project file never
  holds it.
- `collect_job` reads the singleton at each generate, so a change takes
  effect at the next generate with no restart. The `OnceLock` of #4407
  stays: it reads `CAMCRAFT_PLANNER` one time per process. The setting is
  read per job.
- `CAMCRAFT_PLANNER`, when set to a value that is not empty, overrides the
  control. The switch of #4055 (`check_engine` in `run_job`) then decides,
  and its refusal names the variable. The control shows the state of the
  variable, disabled, with the reason as text.
- With the control on and no override, `collect_job` refuses a phase-1 kind
  that the kernel does not plan yet, by name, before any other read. The
  refusal names the setting. v1 never runs in silence. On main the kernel
  plans no phase-1 kind yet, so on main every phase-1 kind is refused.
- MCP and the CLI do not set the singleton: they plan with v1 unless
  `CAMCRAFT_PLANNER` says otherwise.

**Why.** The world is the one input that `collect_job` reads, and only on
the caller's thread, so the jobs of a batch all see one choice. A process
global would let one Settings test change the planner of the other tests
that run in the same process. The check is in a module of its own and in
`collect_job` (`job.rs`). Thus `planner_switch.rs`, `run_job.rs` and
`generate.rs`, which PR #5332 (side/path-kernel into main) changes, are not
touched.

**Open.** The issue asks whether the header of the posted G-code names the
planner. This change does not decide it.
