## #7341 - The 3D Finish bands of the sample read "unsafe", not "ok": the heavy test follows #6165

**Decided.** The toolpath and the post hold do not change. The heavy test
`the_3d_finish_band_generates_with_no_gouge` in
`crates/app/tests/shared_face_bodies_finish.rs` now expects the Generate row
of S1 to read `unsafe` with a `blocking` count above zero. Every Verify
assertion stays (gate ok, no gouge, a blocking `shank_hit`, `held_by == ["S1"]`).

**Why "unsafe" is right.** `post_hold::status_word` (#6165, issue #6123)
returns `unsafe` for a current path (`OpStatus::Ok`) whose post hold has a
blocking warning, and `needs_review` when the hold has review notes only. The
test pins S1's true `shank_hit` (BN-0600, 15 mm flute and 55 mm reach on
118 mm stock). That finding blocks the post, so S1 always holds blocking
warnings and its row must read `unsafe`. It is the word #6123 asks for. The
default-suite twin (`crates/app/tests/mcp/post_refusal_groups.rs`) asserts the
same pair, `unsafe` and `blocking > 0`.

**Not a regression.** Before #6165 the same findings gave "ok" because the row
ignored the hold. On `3fa9d22b8` (before) and on main, with line 133 relaxed
to accept both words, all 12 bands pass and the Verify findings are the same
(band 0: `shank_hit` 6239, `rapid_in_part` 122, `envelope` 1, all blocking,
sum 6362 = the `blocking` of the row). No gouge, `gate.ok` true, `held_by`
`["S1"]` on both. Only the word of the row changed.

**Left open.** The `rapid_in_part` and `envelope` findings of each band are
not pinned. They are named in the issue as an optional follow-up.
