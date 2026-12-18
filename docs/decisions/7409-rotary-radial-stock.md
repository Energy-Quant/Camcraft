## #7409 - A radial stock to leave on Rotary Parallel, Rotary Flow and Rotary Guided

**Decided.** The three rotary ball kinds take a `stock_to_leave` (mm, 0 by
default). Each kind plans its whole program with a ball of radius
`r + stock_to_leave` and then moves each emitted tip back along its own
pose by the allowance (`motion::multiaxis::rotary_leave`). Verify's
envelope law (f) judges such a program against the part grown by the
allowance (`sim::stock_sim::scan_leave`, `VerifyContext::ball_leave`).
The counted review of 2026-12-17 found two gaps in that first cut. The
pass spacing, the rest and the stated band now read the REAL ball
(the items marked "review").

- **One law, three kinds, one place.** A ball of radius `r` whose centre
  stands on the part offset by `s` is a ball of radius `r + s` on the bare
  part. So the centre drop, the pass, pair, spiral and ramp builders, the
  steep-end, thin-end and equator stops, the band guard and every
  swept-ball guard (`prove_path`, the lead and link proofs, the pass chord
  guard) read the grown ball and keep it `s` off the part, as the issue
  asks. Only the tip changes: `tip = centre - r·pose` for the real ball is
  `tip_grown + s·pose`. The centres, the poses and every proof stay as
  planned.
- **The guard proves the emitted path.** The kernel's guards prove the
  segment between the planned centres with a demand of `r + s - TOUCH`
  plus `axis_drift(r + s)`. The laid-down path has the same centres at
  each end, and its real centre swings `axis_drift(r)` off that chord
  between them, which is less. So the proof covers the emitted path, with
  a margin.
- **Arcs.** An arc moves whole only when both ends move by the same
  vector (its pose does not turn); the in-plane part of the shift moves
  the centre word. Any other arc, and a move that does not start where
  the one before it ends, are refused by name. No case of either was
  seen on the fixtures; the refusal is the fail-closed answer.
- **The real ball's scallop.** The cusp is cut by the real ball, so the
  Auto stepover keeps the real ball's scallop law: Flow and Guided state
  `scallop_stepover(r, tol)` to the grown run. Rotary Parallel's raster
  law reads `tool_diameter`, so with no stated stepover its budget is
  scaled by `r / (r + s)`. That gives the real ball's spacing, and the
  chord budget only gets finer.
- **Review: the stepover ceiling is the real ball's.** Rotary Parallel
  runs `scallop_ceiling` on the real params before it grows the ball. A
  stated stepover at or past the real diameter is refused as at 0. The
  first cut judged it against the grown ball: on a flat crown a 6 mm
  ball at 6.5 mm spacing and 3 mm left was accepted, and the real ball
  left an uncut strip. Flow and Guided already check their numbers on
  the real params.
- **0 is bit for bit.** `s == 0` calls the kind unchanged. The project
  file writes the key only when it is not 0 (the `lateral_shift` law),
  and the staleness digest adds bytes only when it is not 0. So every old
  project opens, saves and stamps as before.
- **Negative is refused.** A negative or non-finite value is refused at
  the command and the loader (the sane door, named by
  `field_refusal`'s `stock_to_leave must be 0 or more`), and again in the
  kernel (`check_leave`). The issue lists a negative allowance smaller
  than the ball as a later step. That needs its own proof of the end
  stops for a ball smaller than the tool.
- **Verify.** Law (f) for `Mode::Rotary` with `ball_leave > 0` rolls the
  grown ball on the bare mesh. Its centres are the tips lifted by the
  REAL `r` along each pose. A ball in the allowance then reads as a gouge
  of the op. The allowance itself is not rest.
- **Review: the rest is the real ball's.** The cusp between two passes
  is cut by the real ball on the grown skin, and that cusp is higher
  than the grown ball's on the bare part. So the scan reads each surface
  point on the grown skin (lifted `s` along its own normal; a hidden top
  along the nearest claim's facet normal) against the REAL ball: its
  band, its reach and its rest use `r - s`, and the lattice and the floor
  are sized from it. Contact and reach still test the grown ball on the
  bare facets, which is the same test. At `s == 0` every number is as
  before. On the review's flat crown the scan now reads the real
  1.42 mm cusp, not the grown ball's 0.82 mm. `ball_leave` is a field of
  its own, not `stock_to_leave`. Rotary Offset already feeds its shelf to
  `stock_to_leave`, and its verdicts stay as they were.
- **The leave table.** `stock_to_leave_of` now gives the allowance of the
  three kinds. So the next operation's rest and stock-at-start readings,
  the avoid clearance and the kept-part law read it, as they read every
  other kind's leave.
- **The radial field law is unchanged.** `rotary_hits` carves the stock
  with the real cutter at the emitted tips and convicts only the bands
  above the flute for a cut. The material that the allowance leaves is
  real material that a shank can strike. Reading it as part would hide a
  real collision.
- **Rotary Parallel's links.** Its clearance and retract are tip radii
  (the relink places the grown centre `r + s` above them). With the
  allowance, the link tips stand `s` further out. That is safe, and the
  guide says so.
- **Review: a stated radial band holds the emitted cut.** The first cut
  trimmed the grown tips to the band and then moved them `s` out, so a
  pass ran up to `s` past the outer edge (on a keyed bar with a 6.5 to
  9.8 mm band and 0.5 mm left, to 10.3 mm). That reverses the earlier
  note that called the move outward and safe: a stated band is a limit
  the user sets, and the cut must keep to it. Rotary Parallel now hands
  the trim the band lowered by `s`, so the real tips land in the stated
  band. After the tips move, every cut tip is judged against the
  stated band (within the trim's chord budget, `tol / 4`) and a cut past
  it is refused by name. Rotary Guided's band is in ball-centre radii,
  and the centres do not move, so it holds as stated. Rotary Flow has no
  radial band.
- **Review: an oversized allowance is refused by name.** A value whose
  grown ball has no finite size (for example 1e308) is refused by
  `check_leave` with the allowance named, before any tool check.
- **Review: the next finish reads the declared blank.** The rotary
  radial field law of the next operation carves the declared stock, not
  the stock the allowance pass left. That is the same for every rotary
  kind today. It is safe (more stock is judged than is there), but it can
  flag a link or a holder in stock that the pass already took. A pin
  holds the finish verdict the same with and without the pass ahead of
  it. Wiring the rest stock into the rotary field law is follow-up work:
  it changes the radial field of every rotary kind, not only these three.

**Dropped.**
- A split of `r` into a placement radius and a tip radius at each of
  about thirty kernel sites (pass, spiral, ramp, emitter, helix, guards,
  links, posing). That is more code in files that seven open rotary PRs
  also change. The grown-ball run plus one tip pass is the same geometry.
- A shift of `Finish3DParams::tool_diameter` outside the kernel call.
  The plunge guard (`guard_posed`) reads the same params, and it must
  keep the real tool.
- Judging rest on the bare part with the allowance subtracted, or with
  the grown ball only. The grown ball's cusp on the bare part is lower
  than the real ball's cusp on the grown skin, so both would pass a
  stepover that leaves an uncut strip. The grown ball stays for the
  gouge.

**Cost to change later.** A negative allowance needs a proof of the end
stops and the guards for a ball smaller than the tool, plus a door change.
A per-kind kernel split can replace `rotary_leave` with no change to the
file, MCP or UI.
