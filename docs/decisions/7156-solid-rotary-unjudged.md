## #7156 - The solid and rotary fail-closed arms name the refusal, not a false gouge

**Decided.** When the solid law (`sim/src/verify/solid.rs`) cannot build
the solid index (a non-finite facet) or the tool has no atoms, the path
reads `Warning::EnvelopeUnjudged { at, why }` - at the first rapid in the
envelope's rapid backstop, at the first cutting move otherwise - with
`why` = `ScanRefused` for the refused index and `Unjudgeable` for the
cutterless tool. When the radial field law (`sim/src/verify/rotary.rs`)
cannot build the field (a degenerate axis, a non-finite origin, vertex or
cell) the path reads `EnvelopeUnjudged` with `ScanRefused`; a cutterless
tool or a step the sampler cannot run reads it with `Unjudgeable`. Before
this change the same cases read `Warning::Gouge` (and `RapidInPart` in
the rapid backstop) at the first move - a finding nothing measured.
Measured findings are unchanged: a measured gouge still reads `Gouge`, a
measured band hit still `ShankHit`, and a judged clean path still reads
clean. The post is still held: `EnvelopeUnjudged` blocks.

**Why.** The same disease #7036 and #7087 fixed in the finish envelope
arms: these two arms said "move N cuts past the finish surface" when
nothing was measured. The Prime Directive asks for output that is correct
or visibly refused with a true diagnostic; a false gouge is a wrong
diagnostic, and it sent users to repair a cut that never happened.

**Dropped.**
- Fix the app-side rotary axis fallback (`operation/rotary_law.rs`, the
  `None` branch that reports a `Gouge` when no axis can be read): #7156
  names the two arms in the sim crate; the fallback keeps its fail-closed
  behaviour and holds the post either way.
- Change the empty-mesh clean reads (`solid.rs`'s empty facet slice,
  `rotary.rs`'s empty field): the issue's probe found no real-job path
  that reaches either law with an empty model - an import refuses an
  empty mesh, generation's `usable()` refuses a model with no usable
  geometry, the sketch branch feeds only the 2D kinds (whose contexts
  carry `model: None`), and the post gate guards its solid-law read and
  says "not judged". Residuals recorded: a project file with
  `facets: []` loads (validation has no emptiness check; generation
  refuses it), and the probe op's facet read is the one unguarded call
  site with no user path found to it.
- Add a `why` value for "degenerate axis": the enum is part of the
  cached-path file format (#7036); `ScanRefused` - the field the law
  cannot build from its inputs - covers it without a format change.

**Stack.** The PR opens against `main`, not against
`issue/7036-envelope-unjudged`. **Why.** #7087's head branch lives on a
fork; the branch does not exist in the upstream repository, and a GitHub
base branch must exist in the target repository. The diff against `main`
therefore carries #7087's commits until #7087 merges; after that merge
the merge base moves and the diff narrows to this fix alone - no
retarget needed. **Dropped.** Pushing a copy of the parent's head to the
upstream under the same branch name (a duplicate ref named after another
agent's issue branch), and waiting for #7087 to merge before opening the
PR (blocks this fix with no gain).

**Cost to change later.** None new: `EnvelopeUnjudged` and its `why`
values are already the #7087 file format. A cached path generated before
this change keeps its old `gouge` or `rapid_in_part` warning until it is
generated again; both still hold the post.