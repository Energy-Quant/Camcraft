# 7684 - the Doosan air pin that went stale

## #7684 - the coolant-air test pin is stale, not the post

**What was decided.** The fix for issue #7684 changes the test pin in
`crates/app/tests/coolant_air.rs`, not the Doosan post. The generic air
loop keeps every machine except `Doosan DNM`, and a new test pins what the
DNM control does now: an air ask on a machine that states `Air M7` is
refused by name ("M07 as THROUGH THE SPINDLE COOLANT ON"), and the post
emits no coolant word at all - never M7, never the seeded M8.

**Why.** Main went red at `eeb47bf2c` (post-merge run 50384140467) because
#7319 corrected the Doosan DNM coolant words from the DN Solutions
Operation Manual (#7292): M07 is THROUGH THE SPINDLE COOLANT ON, M88/M89
are clamp words, and the manual gives the DNM control no air word. #7319
updated its own two test files but missed the pin in
`coolant_air.rs`, whose fixture seeds `Flood M8` + `Air M7` on every
generic post and expected the air ask to post M7. That fixture describes
the pre-#7292 Doosan, where M7 was mist / air blast. On the corrected
post, M7 is an alien code for an air ask, and the post refuses it by name
with a diagnostic - the Prime-Directive behavior (a wrong coolant code is
visibly refused, never posted silently) and the decided #7292 behavior
("Nothing is posted"). The ORDER's tie-break (fix the code when the post
emits a wrong coolant code) does not apply: nothing wrong is emitted.
Local pre-fix reading on a trial of main: the test failed at
`coolant_air.rs:127` with exactly that refusal warning on `Doosan DNM`;
the sibling tests stayed green.

**What was considered and dropped.**

- Reverting #7319 instead of fixing the pin: dropped. #7319 implements
  the manual's coolant law and its own pins are green; reverting it would
  restore a post that prints M88/M89 as coolant and M7 as mist, which the
  manual contradicts.
- Dropping `Doosan DNM` from the whole file's loops: dropped. The
  `an_ask_the_machine_lacks_is_refused_by_name` test keeps Doosan in its
  loop and passes (its `Mist M7` fixture yields the "no air coolant code"
  refusal there); only the seeded-air test changes.
- Mapping `Air` to the through-spindle word M07 on the DNM: dropped, as in
  #7292 ("Considered and dropped"): air and through-spindle coolant are
  different functions; a silent substitution would be a wrong code, not a
  refusal.

**What it would cost to change later.** Small. The pin is one test
function; a future machine law that gives the DNM control an air word
changes that one function back. The refusal text in the post
(`assets/posts/doosan-dnm.cps`, `coolantRefusal`) is cited by the pin, so
rewording it needs the test updated in the same PR.