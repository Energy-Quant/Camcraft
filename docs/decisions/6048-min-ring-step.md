# docs/decisions - 6048

## #6048 - refuse a 2D Pocket ring step below the posting lattice

**What was decided.** A 2D Pocket whose derived ring step falls below the
1 um posting lattice is refused by name in `PocketParams::validate`, before
any geometry is built. The floor is `MIN_STEP = 1e-3` mm, a module constant
in `crates/motion/src/machining2d/pocket.rs`. The door reads `tiling_step()`,
the one value both step sources feed, and guards the strategies that close
into rings marching inward: `Waterline`, `OffsetRings`, `Adaptive`, and
`Auto` (which resolves to rings on a round boundary). It refuses the
optimal-load step under `Adaptive` and `OffsetRings` and the stepover under
`Waterline` and `Auto`. `Zigzag` is deliberately out of scope: it lays
straight rows that do not converge, so the converging-ring defect of #5980
does not reach it.

**Why.** The posting lattice is real and 1 um: the CL stream snaps to it
(`crate::cl::moves::lattice` rounds at 1e6 per mm), every shipped post
formats lengths at three decimals (mm), and the CNC stream writes integer
microns. A ring step below 1 um therefore posts moves whose rounded
endpoints are the same word - zero-length motion the machine cannot
execute - which breaks the module contract that every returned path "posts
real motion" (`machining2d/mod.rs`). The defect is the converging ring
family of #5980. Measured on baseline `21ad8f02b` with a 0.4 um step (load
0.004 on a 0.1 mm tool): a 2.0 mm square posted 23,756 moves of which 2,856
round to the same word; the #5980 fuzz loop posted 362,048 moves of which
14,590 round to the same word over 2.57 km of feed. Refusing matches the
Prime Directive (correct, or visibly refused) and the parameter-door pattern
already in `validate`.

**What was considered and dropped.**

- *Clamp the step to 1 um instead of refusing.* Dropped: a clamp silently
  changes the cut geometry - the rings no longer sit at the load the
  operator chose - and would need its own coverage proof. Refusal is the
  honest outcome.
- *Warn and post anyway.* Dropped: the posted program still carries
  zero-word moves; a note does not make the output correct.
- *Guard `Zigzag` too.* Dropped: zigzag lays straight rows that do not
  converge, so #5980's explosive move count does not reach it. An existing
  rest-milling fixture also relies on a sub-lattice zigzag stepover. A
  zigzag stepover below the lattice is left as a separate concern.
- *Add a waterline pass budget in this PR.* Dropped as out of scope:
  `waterline_passes` has no pass budget, so a legal-but-huge span is
  unbounded. That is a separate hole; it gets its own follow-up issue.
- *Rest-milling and 3-D copies of `tiling_step`.* Left: this issue is the
  2D Pocket door. The 3-D ladder and rest paths validate their own steps.
- *UI edit-time hint and the `sane.rs` stamp.* Left: the refusal surfaces
  at command creation, because the command layer re-validates.

**What it would cost to change later.** The door is one constant and one
`if` in `validate`, scoped by a `matches!` over the ring strategies.
Lowering or removing `MIN_STEP` re-opens the zero-word post; raising it
would refuse steps that post correctly; adding `Zigzag` to the `matches!`
would extend the door to rows. The pinning tests in
`crates/motion/tests/machining2d/tiny_step.rs` name both refusal wordings
and a legal counter-case, so the bound is guarded.

## Review-fix round - the counted review of `b9b59f645` (#6068)

**What was decided.** The review (h2-tmike, via mkinney) requested three
changes; all three are made on this branch. This section supersedes the
first round's scoping where they disagree.

1. **One rule for the class.** The `matches!` over the ring strategies is
   gone: the `MIN_STEP` door reads `tiling_step()` for every strategy. The
   defect class is the lattice rounding - a step below 1 um posts moves
   whose rounded endpoints are the same word - not only #5980's
   move-count explosion. A Zigzag row step below 1 um rounds to the same
   Y word and its step link becomes a zero-word move, like the rings'.
   One rule gives one reading of the law (Prime Directive). The review's
   alternative (file a follow-up for Zigzag) is dropped: the class is
   guarded here. The "Guard `Zigzag` too. Dropped" bullet above is
   superseded; its second reason ("an existing rest-milling fixture also
   relies on a sub-lattice zigzag stepover") is answered by the rescale
   below, not by the exclusion.
2. **`GENERATOR_OUTPUT_VERSION` 5 -> 6** (the #3704 law): the generator's
   output changes - a sub-lattice step goes from Ok to refused - so the
   number bumps in the same PR and a cache saved under 5 reads Stale once
   and clears on regenerate. The committed example caches move with it,
   as at the #5781 and #5640 bumps: the catalog caches are rebuilt
   (`cargo xtask catalog`), the three first-part projects are rewritten
   with WRITE_GOLDEN (their .nc kept), and the pins of
   `deburr_cache_stamp` and `wire_stamp` are captured again.
3. **The rest fixture moves to posting scale.** The class rule refuses
   the old sub-micron fixture (1 um tool, 0.5 um stepover, a 20 x 15 um
   pocket) by name. It is rescaled x1000 - 1 mm tool, 0.5 mm stepover,
   a 20 x 15 mm pocket, a 30 mm previous tool - which keeps the plan it
   pins (interior rows kept when the previous tool fits nowhere) and
   posts real motion. Every length in the fixture scales; the assertions
   are relative to the tool diameter and the region, unchanged.

**Pins.** `a_pocket_step_below_the_posting_lattice_is_refused_by_name`
carries a Zigzag and an Auto sub-lattice case (the review NIT);
`a_pocket_step_at_or_above_the_lattice_still_generates` carries a legal
Zigzag step. The "what it would cost to change later" above describes
the first round's `matches!` scoping; the door is unscoped now, so
lowering or removing `MIN_STEP` is the only way to re-open the zero-word
post.

4. **The continuous .nc stays byte-identical.** Under WRITE_GOLDEN the
   committed `examples/first-continuous-4axis-part.nc` moved 3 lines
   (`A-54.141` -> `A-54.14`): a 0.001-degree rounding tie that
   `wrapped_nc::compare` tolerates by name ("allow one 0.001-degree
   step ... All other text remains exact"), and the test's own comment
   says a saved toolpath can differ in a last digit. The #5789 bump kept
   every .nc byte-identical, so this drift is reverted; only the
   .camproj stamp moves.
5. **The rebuilds' non-stamp lines stay.** `cargo xtask catalog` also
   wrote the current save-path output the committed projects lagged:
   `"max_tool_number": 1000` (wrapped.camproj, first-4axis-part.camproj)
   and the R-plane hole-top note strings (hole-work.camproj). The project
   comparison (`continuous_project::compare`) requires equal key sets, so
   a stamp-only edit of those files would fail the posting tests; the
   rebuild output is the sanctioned form. No catalog .nc moved.
6. **main moved under the branch; the two affected catalogs are
   regenerated after the merge.** origin/main advanced to 3627077b0:
   #5619 changed the stepover values of adaptive-pocket and indexed and
   rebuilt their caches (no stamp bump - main stays at 5). The branch
   merges it; `cargo xtask catalog` runs again on the merged tree so the
   v6 stamps of those two files sit on #5619's new parameters. The other
   17 catalog files and the three first-part projects are untouched by
   that merge and keep the recapture committed before it.
7. **The compat baselines move at the #6048 bump too.** The quick gate
   failed `contour_dxf_sketch`:
   `legacy_cache_stamps_and_programs_reopen_current` still held the three
   v5 digests of
   `crates/app/tests/contour_dxf_sketch/open_chain_side_compat.rs`. The
   bump invalidates every stamp, so the three legacy Contour pins move
   like the deburr and wire pins. The file's own comment records the
   recapture at the #5781 and #5640 bumps; the three v6 values are
   captured again here and the comment names the #6048 bump. The
   save/reopen half of the test passed with the stale constants: only the
   pin moved, not the cache path.
8. **The second main merge; the head re-gates on the merged tree.** Main
   moved twice during the round: 3627077b0 -> 7352432d6 (#5821's scoped
   air-stock salt, #5922's carried-stock peck floor, kit work) and on to
   f218c0776 (#5958's kit Post dialog; a UI-only delta). The review asked
   for a quick plan on a green main. The #5821 salt also touches
   `pass_start_stock.rs` and the new `stamp_air_stock.rs`, the light
   lane's `pocket_pass_start` and `offset_pass_start` territory, so the
   light rows of 27f47f071 do not carry to a merged tree. The branch
   merges f218c0776 - clean; the delta since 7352432d6 touches only
   `crates/ui` and docs - and the quick gate and the light lane re-run on
   the merged tree.
   **The salt moves none of this branch's pins.** #5821's salt writes for
   the `Pocket`, `Offset2D` and `Adaptive2D` kinds only, and only on
   `FromModel` stock (`stamp_air_stock::applies`); its own test pins that
   a Contour keeps its stamp. The three compat baselines are Contour. The
   deburr and wire pins are Deburr and Wire kinds. The catalog and
   first-part fixtures do not match `applies()`: `examples/` is untouched
   across the whole main move, and main stayed green with the salt code
   already in it. The merged-tree gate re-runs the catalog and first-part
   suites on the v6 stamps against the salt code; the rows are in the PR.