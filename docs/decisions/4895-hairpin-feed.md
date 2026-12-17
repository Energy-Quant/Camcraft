## #4895 - Turn-backs and corner arcs run at the cut feed until a 2D corner-feed rule exists (Q7)

**Decided.**

- The hairpin stage gives each move a feed class: cut, turn-back, corner
  arc, entry (helix or ramp).
- The helix and a ramp run at the ramp feed (`ramp_feed`,
  `crates/motion/src/approach.rs:160`).
- The turn-backs and the corner arcs run at the cut feed. This is the
  feed that 2D milling gives them today: no corner-feed rule exists for 2D
  milling. The only `CornerRule` is in sheet cutting
  (`crates/motion/src/sheet/rules.rs`).
- The stage PR of the hairpin turn (build step b3) names this gap in its
  body. A 2D corner-feed rule is a later issue. Then it reads the feed
  class, with no change of the geometry.

**Why.**

- Decision 13 of #4895 says "the existing corner-feed rules". For 2D
  milling the existing rule is the cut feed.
- The feed class keeps the later rule a change of one place.
- The cut feed is the safe side for the load: the turn-back cuts no new
  material (it runs behind the front).

**Dropped.**

- Use the sheet `CornerRule` for milling: it is a rule of a different
  process (torch and kerf).
- Invent a reduction factor: no source and no control gives one.

**Cost to change later.** Low. A later rule reads the feed class.
