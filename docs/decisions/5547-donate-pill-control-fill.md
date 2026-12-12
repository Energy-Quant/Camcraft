## #5547 - The Donate pill is a control, not a second primary

**Chosen:** the Donate pill of the app bar wears the bar's own raised
control shade (`theme::app_bar(pal).open`) with the bar text
(`theme::app_bar(pal).text`), built by `donate_pill()` in
`crates/ui/src/egui_app/panes/app_bar.rs`. It never wears the accent fill,
dark or light. The accent fill stays with the one primary action of a
surface (Generate on the operation page) and with the open operation tab.

**Supersedes:** the Donate row of `5546-accent-text-fill.md`. That record
kept the Donate pill on `Tokens::accent_fill()` with a 4.5:1 label; its other
fills (the open operation tab, "New blank") are unchanged. The unit test
`the_donate_pill_is_a_normal_control_that_reads_at_the_body_floor` asserts
that the fill is not the accent and that the label reads 4.5:1
(`contrast::BODY`) on it in both built-in themes; the #5546 structural test
`the_donate_pill_label_reads_at_the_body_tier_in_both_themes` pins the
painted pair, at rest and hovered.

**Why not `field_bg` with `text`:** the first try. The kit paints the pill
label in the bar text (#E6EAF2), not in `ink`, so on the light theme's white
`field_bg` the painted label read 1.21:1. The bar is dark in both themes, so
the control shade of the bar carries its own text.

**Considered and dropped:** a ghost pill (the bar fill) - it reads as plain
text beside the other bar controls; a darker accent fill (#5546) - still a
second primary.

**Cost to change:** two lines in `donate_pill()`; both tests name the pair.
