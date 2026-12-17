## #5591 - 3D Finish boundary pass (first slice: the pass and its feed)

Decided unattended by the issue worker (account
`mkinney`), 2026-12-12.

**1. Where the pass runs: around the rectangle that the raster's cut samples span.**
The Parallel raster spans the shallow facets' bounds padded by a ball radius;
its lines start and end where the march finds ground. The pass walks the four
sides of the `(u, v)` rectangle that the raster's own samples span, each side
marched by the raster's laws (`march_curve`, the same ground, chord and step
budgets), so each pass sample is a centre that the raster itself could cut.
- Why: the padded frame's edge stands a ball radius off the part, where the
  march finds no ground (the first try emitted no pass at all on a block).
  The sample rectangle is where the first and last lines and the line ends
  actually run, which is where the half-diameter engagement is.
- Dropped: following the drive region's polygon. The raster has no region
  polygon (it uses facet bounds); a polygon walk is a new curve family with
  its own laws. That stays a follow-up if a non-rectangular region needs it.
- Its limit is decision 7: where the rectangle is not the edge of the cut
  region, the operation is refused.

**7. The pass covers the edge of the cut region, or the operation is refused by name (review of #6683).**
The rectangle of decision 1 is the edge of the cut region only where that
region is a rectangle along the raster direction. The review measured the
rest: on a 20 mm square the pass cut 3.6 of 80 mm at 30 degrees and 0 mm at
45 degrees, 6.5 of 62.8 mm on a 20 mm disk, 60 of 80 mm on an L shape, and
the note still said that the pass ran around the frame.
- Chosen: a check before any move is emitted
  (`boundary_pass::uncovered`). Each end of each raster line, and every
  sample/segment span not covered in `u` by lines on both sides in `v` (first
  and last lines, concave edge notches, and edge keep-outs), must lie within
  one stepover (plus the finish tolerance) of a cut of the pass. If no
  raster line survives a clip, the pass refuses explicitly rather than
  emitting a pass fragment alone. The links between two
  pieces of the pass are not cuts and do not count. If one point fails, the
  operation is refused, and the message names the point, its distance and
  the stepover. A pass that found no ground is the same refusal, no longer
  a note. A model without shallow ground (no raster line) is refused too:
  the rings alone would run without the pass that the user asked for.
- Why one stepover: a line that starts within one stepover of the pass meets
  at most its stepover of uncut material, which is the purpose of the pass.
- Why a refusal: a pass that covers a part of the edge leaves the rest at
  the full engagement while the user believes that the pass took it. A
  visible refusal is the Prime Directive's answer; the user turns the
  direction to the region's sides or turns the pass off.
- The note now says what the check proved ("within one stepover of each
  line end and of the first and the last line"), not that the pass ran
  around the frame.
- An end of a line is its outermost piece end. A break inside a line (a
  step, a boss, a hole that the ball cannot bridge) is not held to the
  pass: the pass is for the outer edge of the raster. An inner edge keeps
  the engagement that it has without the pass.
- The same law is asked again after the area clip of decision 2 (area
  controls, picked faces, 'Do not touch'). The motion crate hands the app
  the plan of the pass and the lines in XY (`BoundaryPlan`); the app cuts
  both with the clip's own segment law (`finish_clip::boundary_cover`) and
  asks `BoundaryPlan::uncovered_within`. There each end that the clip makes
  on a line is an edge of the region too, beside the outermost ends and
  the first and the last surviving line. If what is left of the pass does
  not come within one stepover of one of them, or nothing is left of the
  pass, the operation is refused by name. This replaces the second half of
  decision 2: a clip that cuts the raster no longer generates with a part
  of the edge uncovered. A clip that cuts nothing changes nothing.
- Dropped: to keep decision 2's clipped pass (the pass cut at the keep-out,
  the lines ending there at the full load). It is the same silent partial
  cover as the turned direction.
- Dropped: a walk of the real edge of the cut region (the polygon of the
  line ends, with the first and the last line). It is a new curve family:
  its own march, its own corner law, a self-intersection law for a concave
  region, and its own gouge proof under the safety floor. Recommended as a
  follow-up issue; this check is then the acceptance test of that walk.
- Dropped: to keep the partial pass with a warning. A warning does not stop
  the heavy cut on the uncovered edge.

**8. A flat end mill or a bull-nose refuses the pass by name (review of #6683).**
A shaped tool takes its own arm of `generate` (`finish3d_shaped`), which
never reaches the Parallel raster, so the pass was dropped without a word.
`finish3d_shaped::refusal` now reads `boundary_pass` and refuses it in the
list of options that the shaped Waterline does not read yet.
- Dropped: a boundary pass for the shaped Waterline. It has no raster.

**2. A 'Do not touch' item, the area controls and picked faces clip the pass like every other move.**
The pass is emitted before the area clip (`finish_clip::clip_path`), so the
clip cuts it where it would enter a keep-out, and the clip's own re-entry laws
and the guard run on it. Superseded in part by decision 7: where the clip
cuts the raster, the operation is now refused, because the clipped pass does
not cover the edge that the clip makes. Pinned: a tower on the raster's left
edge refuses by name; the same tower clear of the plate generates.
- Dropped: walking the protective offset contour around the keep-out. The pass
  stays on the legal side by the clip; a contour walk is a follow-up.

**3. The pass runs on the one-direction Parallel pattern only; other patterns and start/exit picks are refused by name.**
- Why: Parallel is the pattern of the maintainer's report. Crossed patterns
  (Multi, Scallop) and the other families have no single raster frame; the
  start/exit picks choose a raster corner that the pass would have to follow.
  Each combination is a refusal by name, never a silent skip.

**4. `boundary_rpm` is not in this PR.**
The toolpath (`cl::Toolpath`) and every post write one spindle speed for each
section (`Record::Param "SpindleSpeed"`); nothing can change S in the middle
of an operation. A mid-operation S change touches the CL model, the post
engine and each post's dialect (dwell for speed), under the safety floor.
- Recommended: a follow-up issue for the spindle record and the post law.
- This PR: `boundary_pass` and `boundary_feed` only. `Refs #5591`, the issue
  stays open for the rpm.

**5. The feed's machine-limit refusal stays at the post.**
A stated feed is checked at the command (finite and positive, `sane`). The
per-move feed check against the machine's axis limits already holds the post
(`machine/check.rs`), and it reads the boundary moves like every other move.
- Dropped: a second generate-time check; it would repeat the post's law.

**6. Two flat fields, no version step.**
`boundary_pass: bool` (absent = off) and `boundary_feed: Option<f64>` (absent
= the operation's feed), `#[serde(default)]` and skipped when default, so
every earlier file reads and writes unchanged. The digest writes a tag byte
`0x52` only when the pass is on, so every earlier op keeps its stamp, and an
inert saved feed with the pass off is no move change.

**Cost to change later:** low. The pass is one module
(`crates/motion/src/finishing3d/boundary_pass.rs`) behind one optional
argument of `raster_pass_seamed`; the fields are additive. A walk of the
real edge replaces `frame_runs` only; `uncovered` then stays as its check,
and each refusal of decision 7 becomes a path.
