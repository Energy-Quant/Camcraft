## #7342 - Rotary Flow states a lean or a lateral shift, never both; a one-rotary machine leans only about its rotary

**The reporter's decision (verbatim):** "keep lead lag but only let one or the
other be selected for 4 and 5 axis."

**Decided.**
1. **One or the other, on every machine.** The Rotary Flow page disables the
   Lateral shift row while a tool lead or lag angle is set, and the lead and
   lag rows while a shift is set. Each disabled row has one line that says
   why. A project that states both (an old file, or MCP) keeps both rows open
   so either can be cleared, and generate refuses it by name:
   "Rotary Flow: lead/lag and shift both set; pick one - ...". The kernel is
   never handed both; before this, it added them, and the sum depended on the
   pass's circulation.
2. **A one-rotary machine** (the mounted machine states exactly one rotary:
   a 4-axis A or B table, or a mill-turn's C) leans the tool only about that
   rotary.
   - **Lag** tilts the tool across the feed. On Rotary Flow the passes run
     round the part, so the lag tilts the tool toward the rotary axis, and no
     turn about the rotary reaches it. It is refused at generate by name on
     such a machine, permanently.
   - **Lead** is a lean with the feed. Round the part it is a turn about the
     rotary: the same freedom as the lateral shift, held as an angle instead
     of an offset (`d = ρc·sin φ`). On a pass that runs exactly round the
     part (a ring band, Lift link) main already generates and posts a small
     lead with A words only, so this PR leaves the lead to the kernel and the
     post as on main. On a helical or Spiral pass the free lead leaks into B,
     and the post refuses those moves (about 5,300 errors on the issue's
     Spiral probe). The recommended option is to realise the lead about the
     rotary (the tool turns the lead angle about A, its sense from the
     pass's circulation), so it posts on every pass. That needs the kernel
     change of the second PR (with the pose-jump fix).
   - Rejected: hiding lead and lag on 4-axis (the reporter keeps them), and
     storing a lead as a shift or the other way round (exact at one radius
     only; on an oval it would silently change the program).
3. **Labels.** The rows say "Tool lead angle" / "Tool lag angle", and their
   hover tips say they are tool angles, not the lead-in/out arc of #6762.
   Rotary Flow has no lead-in/out row yet (`pass_lead` is not plumbed to the
   operation), so there is nothing to rename.
4. **Not done: the contact-angle range.** A read-only `asin(d/ρc)` beside the
   shift needs the band's smallest and largest centre radius, which the page
   does not hold; reading it from the model each frame breaks the frame-cost
   rule (#2238). It is left for a cached read.

**Where.** `crates/app/src/operation/rotary_flow_lean.rs` (the gate),
`crates/app/src/operation/stamp_7342.rs` (the stamp salt),
`crates/ui/src/egui_app/rotary_flow_lean.rs` (the page rows).

**Pins.** `crates/app/tests/operations/rotary_flow_lean.rs`, the
`stamp_7342` unit tests (a cache saved before this change reads stale),
`camcraft-ui` `egui_app::tests::rotary_flow_lean_page`, and the unit tests of
the gate.
