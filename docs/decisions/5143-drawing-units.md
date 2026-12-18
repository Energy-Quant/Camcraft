## #5143 - One unit rule and one tolerance set for 2D drawings (step D2 of #5142)

**Decided.** `camcraft_geometry::drawing` gets `resolve_units(drawing, stated, policy)`,
`scale_to_mm`, `DrawingTolerances` (with `validate()` and `check_curves()`) and four presets.
No caller uses them in this step. The steps U1-U4 and L1-L3 of #5142 move the callers one at a
time. The three policies copy the rules of today's callers exactly:

| Policy | Caller today | Rule |
|---|---|---|
| `FileWins` | `dxf_profile_units::dxf_scale`, `tool_profile_dxf` | the file unit wins; the call unit is used only for a file with no unit; a contradicting call unit is refused with the #6559 text |
| `CallerWins` | `SketchData::from_dxf` | the call unit wins, also over an unsupported code |
| `RefuseBoth` | `svg::parse` (`SizeStated`) | a file unit and a call unit together are refused, also when they agree |

Each policy refuses no unit from file and call (with the extents of `sketch_data::bounds`), an
unsupported code that the policy keeps, and a scale that is not finite positive. `scale_to_mm`
refuses a coordinate or radius that is not finite after the scale.

**Why.** The direction check of 11 Dec on #5143 asks for D2 with no caller and the #6559
refusal kept. A pin can only hold the later moves byte-identical if each policy equals its
caller now. The tests in `crates/geometry/tests/svg/drawing_units.rs` run each case of the unit
table of the #5143 thread through the real caller and through `resolve_units`, and compare.

**Dropped.**
- The policy names of the issue body (`FallbackOnly`, `OverrideAllowed`, `RefuseConflict`).
  After #6559 the file-wins rule also refuses a conflict, and the SVG rule refuses an agreeing
  unit too. The names of the #5142 step table (`FileWins`, `CallerWins`, `RefuseBoth`) say what
  happens.
- "Every policy refuses `Unsupported`" (issue body). The sketch import of today lets a call unit
  replace an unsupported code. Q1 on #5142 has no answer, thus the rule of today stays.
- The curve check inside `resolve_units`. Only the sketch path checks the curve bound today. It
  is `DrawingTolerances::check_curves`, so that the profile paths do not get a new refusal when
  they move to `resolve_units`.
- A fifth field for `tool_profile_dxf` `CROSS_TOL` (1e-5). The issue names four fields; L2
  decides where that constant goes.
- A new test binary. The tests join the SVG directory suite, whose gate map already covers
  `svg` and `sketch_data`. The DXF suite root is over 400 lines.

**Cost to change.** Low while no caller uses the functions: a rename or a policy change edits
`drawing/resolve.rs` and its test file only. After U1-U4, a policy change is a behaviour change
of that import path and needs its own issue.
