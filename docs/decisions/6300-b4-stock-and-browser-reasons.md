## #6300 - setup stock pick and Browser "not set" reasons go to the Issues card (slice B4)

**What was decided.** The setup page stock pick shows "Cannot carry what
<setup> leaves behind - see Issues"; the disabled radio hover says "Refused -
see Issues". The reason and the way out are a derived Issues row
(`issues_card/stock_reasons.rs`, new fix "Show stock source"). Failed when
the setup takes the carried stock and cannot get it. Note when the setup has
its own stock, and only while its Settings page is open. The Browser Machine
row hover says "Not set - see Issues"; the reason already is the "No machine"
row.

**Why.** UI owner rules on #6176: a page shows a state word, the Issues card
shows the reason.

**Dropped.** Not changed, on purpose: the Apply hint (it names the value
being edited now, the allowed short line); the Clear and Delete hovers (state
facts, not refusals); the Export Agie inspection refusal (already one short
line); the banner details of `layout/status.rs` (open PR #7254 edits that
file). The Post page, Post dialog and Machines window are out of scope.

**Cost to change.** Low: one module, one fix variant, two page lines.
