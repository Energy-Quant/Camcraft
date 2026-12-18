## #7453 - a tap in a cycle that does not tap is refused in the cycle kernel

**What was decided.** `refuse_solid_cycle` in
`crates/motion/src/drilling/cycle.rs` refuses a Tap tool in each cycle
kind that is not Tap or Floating tap (Spot, Drill, Peck, Deep, Bore, Back
bore, Ream, Fine bore), per hole, with the words "a tap only taps: use the
Tap, Floating tap or Auto cycle, not a <cycle> cycle, at (x, y)". The app
adds the operation's name. Auto on a tap still resolves to Tap
(`auto_kind`), so it is not touched. The refused operation caches no path,
so a later drill gets no stock credit from it; the credit code in
`crates/app/src/rest/ahead.rs` is not changed.

**Why.** It is the rule next to the spot-drill rule of #897 ("a spot drill
only spots"), in the one place each Z-hole and cross-hole cycle passes, so
one check covers the mill, the lathe axial hole and the cross hole. It
names the tool kind and the cycle, as the issue asks. A refused operation
has no path, which closes the credit hole of the issue's second row without
a change to the credit code (#7441, draft #7459, moves that code into
`rest::credit::of`; this fix does not touch it, so the two do not
conflict).

**Considered and dropped.**
- A refusal at command time (create/edit of the Drill operation): the tool
  of an operation can change after it is made (tool library edit, tool
  swap), so the generate-time kernel check is needed anyway. A command-time
  check can come later as an extra door; it is not needed for safety.
- Setting the `taps` flag for any cycle on a Tap tool
  (`generate.rs:3722`): the tap entry law would then judge the hole, but a
  G86 or G85 feed of a tap still has no thread sync. A boring cycle is not
  a tapping cycle.
- Changing the stock credit of a Bore tool in `rest/ahead.rs`: not needed
  once the tap in a boring cycle cannot generate; #7452 and #7459 own that
  code.
- The kind-and-cycle table (`tests_kind_cycle.rs`): the Tap row changes from
  "solid" to "tap-only" in the Spot, Drill, Peck and Deep cells (the new
  rule fires before the centre-cut rule), and from a run to "tap-only" in
  the Bore, Back bore, Ream and Fine bore cells.
