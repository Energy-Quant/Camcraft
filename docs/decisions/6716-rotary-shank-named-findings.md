## #6716 - the rotary shank/holder finding names its spot and its cause, and the report groups them

**What happened.** The maintainer's oval-with-angled-end part (Rotary Flow, two chain-selected
sides, a 5/32 ball against a dia 92.04 cylinder stock) generated 71,050 moves, and the verify
report held the post with 12,139 identical bare warnings - "shank/holder at move N collides with
the uncut stock" - from move 4 through move 70,803, with no location, no cause and no grouping.

**Diagnosis (instrumented run on main 2b473cab0).** The law is right. The tool tip rides at
radius ~26.0 mm; at the minor-axis azimuths the stock stands at ~41.3 mm - 15.3 to 16.0 mm above
the cut surface. The flute is 15.875 mm long: it ends at 41.16 mm, 0.13 mm short of the standing
stock. The carve rule needs the flute to straddle the standing radius; it does not (it is buried
0.13 mm short), so the material stays standing, and the shank band's leading edge - exactly where
the flute ends - is convicted: `tin 41.16 < M 41.29 - allow 0.01`. This is a true 0.13 mm shank
graze at the flute-reach limit, a true positive. The machining-side fix for that setup is to rough
the stock below flute reach first (or a longer flute, or a smaller stock). The bug is the report:
a real collision buried under 12,139 locationless, causeless lines.

**What was decided.**

1. `Warning::ShankHit` gains `point: Option<[f64; 3]>` and `short_mm: f64`, both `#[serde(default)]`
   - the spot on the standing material where the band met it (the world point on the convicted
   cell's ray at the standing radius, in the path's frame) and the radial depth the band's leading
   edge stands inside it. This is the `HolderHit { at, part, short_mm }` pattern read radially.
   The variant names and the cache format are unchanged: an old cache reads as `None`/`0.0`, and
   old code reads a new cache (serde skips the unknown fields).
2. The rotary law fills them. `Field::check` tracks the worst convicted cell of each material: on
   the standing material the largest `M - tin` with the point on `M`, and, when the part was
   touched, the largest `P - tin` with the point on the part's own surface `P`. A part finding
   names the part's skin and the depth inside the part, never the stock's (review of 2026-12-14:
   the first head named the stock's point and depth for both). The text names the spot (`at X.. Y.. Z..`), the cause (the flute's reach
   ends `short_mm` short of the standing stock or the part) and the fix (rough below flute reach,
   or use a longer flute). Without the payload the text is the bare one, byte for byte.
3. The display fold moved from the UI (`warning_fold.rs`) to the sim crate beside the warning type
   (`verify/warning_fold.rs`, with the `moves_named`/`first_move` readers it uses; review of
   2026-12-14: code over domain values only belongs in the crate that owns them), re-exported by
   the app's `warned_moves`. The verify report's warnings row (`op_view`) now emits it: one named line per group of the same
   kind, the group's size spelled after it. The maintainer's report becomes one line - the first
   convicted move's named finding, then "repeated on 12,138 more moves (to 70803)". The pane reads
   the same fold through a re-export: one implementation, two surfaces.
4. Both post-refusal grouping surfaces drop the new payload, so one cause still groups into one
   line. The refusal summary's `move_key` zeroes `point`/`short_mm`; the long refusal list
   (`post_refusal_groups::warning_list`, the status line and the MCP error) groups by text around
   "move N", and `finding_core` cuts the named tail - the spot's own ` at X` marker and the cause
   after it - from that key. Without the cuts, each of the 12,139 findings carries its own spot and
   the surfaces show 12,139 lines instead of the one grouped line. A single finding still speaks in
   full (its line keeps the spot and the cause); a group speaks in the surface's general words.
   This diverges from `HolderHit`, whose `short_mm` stays in the summary key: a lathe holder's rubs
   are few and each depth is a distinct rub, while the rotary law convicts nearly every move of one
   cause.

**Why.** The issue's complaint was the report, not the law: a true collision that cannot be
located or explained is unusable, and 12,139 identical lines hide it. The codebase already names
findings (`HolderHit.short_mm`, `AvoidHit.short_mm`, the envelope's measurements, `FluteShort`'s
flute and depth) and already folds display lines (#261, #6030). This PR applies both patterns to
the rotary shank finding, and extends the fold to the report that lacked it.

**What was considered and dropped.**

- A new warning variant for the rotary reach. Dropped: about ten semantic consumers match
  `ShankHit` by name (`flute_law`, `stock_top_law`, `turning_pick_verdict`, `prior_reread`,
  `probe_op`, `mark_law`, `prior`, `tap_core`, `turning_feeds`, `warned_moves`), and a new variant
  would slip through them silently, changing what those laws see. Extending the existing variant
  keeps every law's view; the compiler finds every construction site and pattern.
- Emitting one warning per contiguous run of convicted moves instead of one per move. Dropped: it
  would break the per-move contract the downstream laws and pins rest on (the module's "one
  warning per move", convicted-move exclusion in the probe law, the fold's last-move tracking).
  Grouping belongs in the display fold, where it already lives.
- Folding the MCP job's findings. Dropped: findings are structured data, one per move with the
  move index; an agent groups them, and the human-readable report row is the folded one. The
  generation log's raw count stays raw (it is honest), and the folded line spells out the group.
- Filling `point`/`short_mm` in the axial laws too (reach, solid, undercut, the sample batch, the
  turning feeds). Not done: they read depth against a column, not a radial spot. The fields are
  there for them to adopt when a law reads a spot; this issue is the rotary law's.

**Cost to change later.** The two fields are additive and defaulted: dropping them later is a
file-format change (old caches still read; new ones lose the names). The fold's move is reversible
- the UI re-export is a one-line shim. The worst-cell reading is the worst the scan reached before
its part-hit early stop; a later, exact reading would only refine the named spot, never the
verdict.