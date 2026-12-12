## #6185 - state words on rows and bands, reasons in the Issues card

**Decided (owner, on #6176: comments 7513185766, 7513967657, 7532441756).**
Rows only say that something is blocked. All real error messages go in the
Issues card. A Fixture row shows only "box only". The Stale band shows only
"Stale". The Issues pill has a hover tooltip with the Issues-card text. A
refusal toast may carry one short reason line.

**Decided (owner, #6176 comment 7513967657, answer 3: "Show only
'stale'").** The Stale band and the status line show the word "Stale" only.
The facts ("N moves cached, not current", the warning count) are in the
Stale row of the Issues card, with the reason, and so in the pill tooltip.

**Decided by the worker (unattended):**

- A fixture judged by its box gets a Note row in the Issues card with the
  reason (`MeshState::detail()`) and a new fix, `Fix::ShowFixture`, that
  selects the fixture. Dropped: a new card section for fixtures (one more
  list to keep in step with the rows).
- The tooltip is a click-through overlay node on the Issues pill
  (`workspace/issues_tip.rs`). Its text is the cause of each card row, one to
  a line, and the AccessKit description carries the same text, so keyboard
  focus shows it. Dropped: a second text source for the tooltip.
- The Fixtures page line says "Collision: box only" (the word). The reason is
  in the Issues card.
- The Stale band no longer holds its warning and struck-fixture lines. They
  follow the cause in the card's Stale row.
- The pill tooltip stops at 8 lines ("...and N more") and wraps at a fixed
  width. The AccessKit description keeps the whole text.
- A fixture judged by its box is a Note row, so the pill no longer reads "No
  issues" while such a fixture stands.

**Cost to change later:** small. The words are in `MeshState::label()` and
the band sub line. The reasons are in `issues_card/rows.rs`.
