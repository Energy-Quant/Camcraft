## #6300 - Wire and Sinker page reasons go to the Issues card (slice B3)

**What was decided.** The Wire Contour compensation line, the Sinker Burn
measured-wear line and the Sinker Burn missing-condition hover show a state
word only. Each reason is a derived Issues row (`issues_card/edm_reasons.rs`,
level Failed, fix "open the operation page"). The rows read the open page
draft at read time, so nothing is stored.

**Why.** UI owner rules on #6176: a page shows a state word, the Issues card
shows the reason.

**Dropped.** The static help hovers of these pages ("... is refused") state
the rule of a field and not the state of the draft. They stay for a later
slice. The "refused by name" captions under the pick rows stay: they are the
allowed consequence line of a safety rule. The missing-condition hover is
removed and not replaced: the Condition gap and Condition undersize rows
already say "not stated".

**Cost to change.** Low: one module and three page lines.
