# 5962 slice 7: form seam leftovers

Issue #5962, slice 7.

## Chosen

- `button_enabled_fill` (a plain egui button with a hand-set fill) is now
  `button_next_step`. It takes the kit primary button while the step is the
  next one, and the plain kit button otherwise. The kit sets the ink on the
  fill, so the #5546 contrast pin (`the_new_blank_label_reads_at_the_body_tier_on_its_fill`)
  holds with no local on-accent colour.
- The eight `op_tab_*` / `font_op_tab` theme tokens are removed. No code reads
  them since slice 5. Their keys go to `RETIRED_GEOM_NAMES`: an old theme file
  that has them still loads, and the keys are ignored.
- The `Icon::Sec*` glyphs stay. The slice 5 note said that the tokens go
  "with their masters" (these glyphs). This slice departs from it: it removes
  the tokens and keeps the glyphs. The owner has an open question whether the
  section tabs get small icons back, and removing the glyph files would make
  that harder. The glyphs cost no runtime.
- Visible change: on the dark theme the "New blank" ink is now black on a
  lighter blue fill (before: white on a darker blue). On the light theme the
  fill is a little lighter. A disabled "New blank" is now the plain kit
  button, like "New from template" (before: a plain egui button). A kit theme
  with a bevel draws the primary like a normal button: that is the kit's
  design. The contrast of the label is pinned on every kit theme, at rest and
  hovered (`machines_new_blank_themes`).
- Wider effect, found by the pre-review: the kit draws each primary button
  (each dialog OK, "New blank") from `form_primary_fill` and `on_accent`.
  `KIT_COLOUR_FIXES` (#6623) corrected only the `accent` of `solarized-light`,
  so the primary button still read white on `#268bd2` (3.68:1; the old
  "New blank" read at least 4.5:1 there). `solarized-dark` read 4.08:1 for the
  label. The fix is at that one place: `solarized-light` also sets
  `form_primary` and `form_primary_fill` to `#1f6fa8` (5.39:1 at rest), and
  `solarized-dark` sets `on_accent` to black on its own accent `#268bd2`
  (5.71:1 at rest). No colour is set at the button. Both themes keep
  `contrast::readable`. Every kit theme without an entry keeps its tokens
  (`a_kit_theme_with_no_correction_keeps_its_tokens`). Each dialog OK button
  in these two themes changes with this: see the screenshot pair.
- Two primary buttons can be on one screen (the Machines pane beside the
  Properties pane with its Generate button). They sit in two panes, so each
  pane has one next step.

## Dropped

- `list_row` stays a plain label. It carries rich text (colour, weak, strong)
  from many callers. The kit `layout::text` draws a read-only line, but in
  fixed styles and not in a colour that the caller picks.
- `text_field` and `button_sized` stay plain egui in this slice. The kit has
  these parts (`fields::text_field`, `actions::button_at`). They are not
  converted in this slice.
- `radio_value` and `radio_pair` stay: the owner decided on #6302 that radio
  buttons become the kit `segmented` or the dropdown. Another slice
  (`issue/6302-g5-segmented`) does that.
- `choice_button_enabled` stays: it sits inside an egui combo popup.
- The fields seam files (`fields*.rs`) and `op_page/header.rs`: not touched.
  The commit policy (#5038) and the number rounding rules stay as they are.
