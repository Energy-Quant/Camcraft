# 5962 slice 6: the plan-B status band on the kit banner

Issue #5962, slice 6 (the status band of the operation page,
`op_page/band.rs`).

## Chosen

- `band::draw` draws through the kit notice band (`solidcraft_ui_kit::banner`).
  The kit draws the fill, the border, the corner radius and the margins.
  The status tone picks the kit tone: Ok is Success, Warn is Warning,
  Error is Error, Quiet is Neutral (`kit_tone`).
- The content stays ours: the state glyph, the one state word, the estimate,
  the wrapping sub line (it scrolls only past its cap), the "See Issues"
  link and the Details toggle. The word and the glyph keep the colour-vision
  inks (`text_inks`), so a colour-blind user still reads the tone.
- Deleted: the 3 px accent bar, its painter code and `BAND_BAR_W`.

## Visible change

- The band is a tone-filled, bordered kit card. It has no accent bar on the
  left. The tone is in the fill, the glyph and the word.

## Dropped

- A local copy of the bar. Owner decision of 6 Dec 2026: conform to SolidCraft.
- The `Icon::Sec*` glyphs and the `op_tab_*` theme tokens. They are still in
  use on main until PR #7167 merges. A later slice removes them.

## SolidCraft proposal (kit gap)

The kit `banner` is a container only. A status band needs a state glyph, one
state word, an optional detail line that wraps, a link and a Details toggle.
Proposal: a `status_band` part with those slots and the detail scroll cap.
