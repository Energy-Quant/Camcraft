## #3321 - Fanuc: AI contour control is off at the G43.4 arm and at G31

**What was decided.** In `assets/posts/fanuc.cps`, when AI contour control
(`G05.1 Q1`, option `aiContourControl`) is armed:

- the TCPM arm in `tilt()` is written as `G05.1 Q0`, `G43.4 H..`,
  `G05.1 Q1 R<level>`. AICC is armed again after the arm, so the leaned cut
  keeps AICC, as an upright cut of the same operation does;
- each G31 skip (`onProbeMove`, `onProbeGuard`) is preceded by `aiccOff()`.
  AICC is not armed again in that section. A probe move with a turning
  spindle is rare (a touch-probe section never arms AICC, #2603); a
  section that loses AICC after a probe is slower, not wrong.

No G49 needed a change: each G49 of the post is written before `aiccOn()`
(the preamble) or after `smoothOff()` (the section end, `afterOp()`,
`onClose`).

**Why.** Fanuc documents a list of G codes that are not commanded in AI
contour control mode; tool length and tool centre point compensation
changes and the skip function are the usual entries. The post already turns
AICC off before a canned cycle (#2603). The same rule now covers the two
other blocks that the issue names. The off/on bracket is the narrowest form:
the control leaves look-ahead for one block, then the cut runs as before.

When the section's first move arms TCPM, the program has `G05.1 Q1 R5`
(preamble), `G05.1 Q0`, `G43.4 H..`, `G05.1 Q1 R5` in a row. The first pair
is redundant but harmless; removing it means moving the arm decision into
the preamble (dropped below).

**Considered and dropped.**

- Arm G43.4 before `aiccOn()` in the preamble: the post arms TCPM at the
  first leaned move, not at the section start, and an upright section must
  not arm it. Moving the arm changes the 5-axis output of each section.
- Leave AICC off after the G43.4 arm: safe, but the leaned cut loses AICC
  for no reason that the documentation states.
- Refuse AICC on a 5-axis section by name: loses a working feature.

**Not confirmed.** The order was not run on a control. The exact Fanuc
manual list for the owner's 31i-A5 is not in the repository; the bracket
follows the general rule (no mode change under AICC) that the post already
applies to canned cycles.

**Cost to change later.** One function (`tilt()`) and two probe hooks; the
pins are in `crates/post/tests/script_dialects/fanuc_aicc_tcpm.rs`.
