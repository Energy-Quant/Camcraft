## #7293 - Sodick wire EDM files: X/Y travel is -L..L

**Decided.** `sodick-alc400g.mch` and `sodick-aq600l.mch` state the X and Y
`travel` as the full stroke each way from the work origin: ALC400G X
-400..400, Y -300..300; AQ600L X -600..600, Y -400..400. The `stroke` keys
(400 / 300 and 600 / 400) stay and judge the span of one set-up. U and V stay
centred on zero, because their zero is the vertical wire, a fixed point on the
machine. The descriptions no longer say that each travel is centred on zero.
`shipped_strokes.rs` drops its `CENTRED` exemption, so each shipped file with
a stroke follows the `-L..L` rule; the two file tests pin the exact bands.

**Why.** The house rule for `travel` (`assets/machines/AGENTS.md`, #457,
#6595) is `-L..L`, because a machine file cannot know where the work origin is
on the slide. The centred band refused a legal program, for example a 250 mm
span from an origin near one end of the 400 mm ALC400G stroke. The stroke
check (#5767, #5817) already judges the real limit.

**Dropped.** Keeping the centred X/Y band with a note: it stays stricter than
the machine and refuses legal work. Changing U/V too: their zero is the wire,
so a centred band is the real guide limit (the issue keeps them out of scope).

**Cost to change later.** Two data lines in each file and the pins in
`crates/app/tests/sodick_alc400g.rs`, `crates/app/tests/wire_post/sodick_aq600l.rs`
and `crates/post/tests/post_engine/shipped_strokes.rs`.
