## #2832 - Equal depth steps on Face, Trace, Engrave and Trochoidal Slot: the flag rides in the kind's `picks` value

**Question.** #2012 put the equal-steps ladder in `links.approach.equal_steps`. Face (staged), Trace, Engrave and Trochoidal Slot step down in depth but have no `links` object, so they could not save the mode. Where does their parameter live?

**What was decided**

1. Each of the four kinds keeps the flag in its existing `picks` field, whose type for these four is now `operation::LadderPicks { path: PathPicks, equal_steps: bool }` (`types/ladder_picks.rs`). It derefs to the `PathPicks`, so every pick reader is unchanged. Off is the default (`LadderPicks::default()`). The variants get no new field.
2. The project file key is `equal_steps`, at the top level of the operation's params object. It is written only when on. A file without the key is the remainder ladder, so each earlier file reads and saves as before and there is no file version step (the rule of `blend_turns`, and of #2012's own key).
3. The mode stays one function. The app sends the stepdown through `machining2d::equal_stepdown(top, bottom, stepdown)` before it fills the generator's parameters (`OpParams::ladder_stepdown`, which now reads the kind's own flag or the approach's). The generators and the level law (`cut_levels_under`) do not change, and `crates/motion` is not touched.
4. `OpParams::equal_steps()` is the one reader of the mode for all kinds: `picks.equal_steps` on these four, the approach's flag on a kind with links.
5. Face reads the flag only when it is staged (Top Z and a stepdown). The span is Top Z down to the adjusted Cut Z. The page shows the row only for a staged Face, and "Stage down to Cut Z" off clears the flag with the Top Z and the stepdown.
6. An edge-follow Trace (#6509) steps its depth under the edge, not Top Z to Bottom Z. Its span is that depth: `equal_stepdown(depth, 0, stepdown)`.
7. The stamp writes one byte (the approach's own `0xC9`) at the end of the kind's digest, only when on. Each earlier operation keeps its stamp.
8. The MCP `edit_operation` patch is `{"params": {"equal_steps": true}}` on these kinds. The patch goes through the file mirror, so it needed no MCP code.

**Why**

- The issue asks for a saved parameter on each of the four operations, with undo, a project key and an MCP field. A value inside `OpParams` gets all three from what is there: `EditOperationParams` swaps the whole params value, the file mirror writes it, and the MCP patch is a merge over the file mirror.
- Why `picks` and not a field of its own (the first version of this PR): a new field of an enum variant must be named in every literal of that variant (Rust has no `..Default::default()` for enum variants). The tree holds about 680 literals of the four variants, mostly tests, and main adds new ones every few days. The first version named `equal_steps: false` in about 320 of them, and each new literal on main broke the merge (reviews 6352829895, 6357989954, 6364325325). Every literal of the four already fills `picks` with `Default::default()` (about 320 sites) or matches it with `..`, so the flag in that value needs no literal edit, now or later.
- The default must not move posted G-code. With the flag off the stepdown reaches the generator as the same float, so each golden file and each saved project keeps its bytes.
- One function for the mode keeps one level law (#2012, point 3). The bounds are the function's own: the same number of levels as the remainder ladder, the last level at the bottom, no step over the stepdown.

**Considered and dropped**

- **A field of its own on the four variants (the first version).** Rejected for the literal race above: about 320 literal edits, and every new literal on main is a compile error in the merge.
- **A field of `schema::Operation` beside `params`.** `Operation` has no `Default`; the tree has about 130 `Operation { .. }` literals and main adds them too, so it is the same race. It also leaves `OpParams`, so the stamp, the generator's `ladder_stepdown`, the page draft and `EditOperationParams` would all need a second input.
- **A new ECS component on the operation entity.** No literal sites, but save, load, copy, paste, setup moves, delete-undo, MCP and the page draft would each have to carry it; a path that forgets it drops the flag silently, where a missing field is a compile error.
- **A field of `PathPicks` (`crates/motion`).** About 80 `PathPicks { .. }` literals (mostly in `crates/motion`), it would put the flag on every kind with picks, and it changes the motion crate.
- **A `#[serde(flatten)]` side struct.** It shapes the file, not `OpParams`; the variants would still need the field. The file key stays a plain `equal_steps` on the params object.
- **Give the four kinds a `links` object.** `Links` also carries the level and pass links, the transition, the approach distances, the feed-start height and the compensation mode. These kinds read none of them. Each would need a refusal or a hidden row, and a `links` key in their files would promise behaviour that is not there.
- **A new shared `ladder` object (`{ stepdown, equal_steps }`) on all depth-stepping kinds.** It is the tidier shape, but it moves the `stepdown` key of every kind and needs a file migration and a version step. That is a refactor of #2012, not this issue.
- **A flag in the motion crate's parameter structs (`FaceParams`, `TraceParams`, `TrochoidParams`).** The generators read the stepdown only to build the ladder, so the app can hand them the ladder's stepdown. A flag there would change `crates/motion` for no new behaviour and would add a second place that reads the mode.
- **A file version step.** An older build that opens a file with the key on ignores the key (`ParamsDto` and `TrochoidDto` do not deny unknown fields) and cuts the remainder ladder: the same bottom, the same number of levels, no step over the stepdown. If it saves the file again, the key is gone. That is the safe side, and it is what #2012 chose for its key.

**Cost to change later**

- Moving the flag (for example into a shared `ladder` object) is a file migration for the files that have the key on, plus the few places that read `picks.equal_steps` (the reader, the stamp, the two DTOs and the three pages). No literal of the four variants names it.
- What still needs an edit when it lands: code that puts a whole `PathPicks` value into the `picks` of one of the four kinds (a literal `picks: PathPicks { .. }` or `*picks = path_picks`) writes `Default::default()`, `.into()` or `picks.path`, and a match that binds `picks` of one of the four together with another kind in one or-pattern takes its own arm. The tree had 8 such values (4 seeds, 4 tests) and 3 such matches (`pick_kinds.rs` twice, the UI start/exit readers); a literal with `picks: Default::default()` or `..` needs nothing.
- `LadderPicks` derefs to `PathPicks`, so a reader of the picks does not see the flag. Code that copies picks from one op to another through `path_picks()` copies the picks only, as before.

**Pinned by**

- `crates/app/tests/equal_steps/four_ops.rs`: the levels of both modes for each kind (stock top at Top Z, and stock over Top Z), nothing under the bottom, no step over the stepdown, undo, the file key only when on with a byte-for-byte round trip, an earlier file without the key opening with the remainder ladder, the stamp, and the MCP field.
- `crates/app/tests/sketch_engrave_trace/edge_follow.rs`: `the_edge_follow_passes_read_the_ladder_mode`.
- `crates/ui/src/egui_app/tests/equal_steps_rows.rs`: the row on each page.
