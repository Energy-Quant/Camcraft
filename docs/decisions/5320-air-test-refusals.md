## #5320 - Haas air test: every canned cycle is refused, and a refused program number is never replaced

**What was decided**

1. With the `airTest` option on, the Haas post refuses the whole program
   (a thrown refusal, no program is written) for each of these records,
   wherever the record stands in the stream - before a `SECTION`, inside
   one, after one, or in a stream with no `SECTION`:
   - a `TOOL` record (`onToolChange`);
   - a spindle speed above 0 (`onSpindleSpeed`); a stated 0 rpm starts
     nothing and is not refused;
   - every canned cycle (`onCycle`): SPOT, DRILL, PECK, DEEP, TAP, BORE,
     BACKBORE, REAM and FINEBORE.
2. A tapping cycle with no stated spindle speed is refused by name outside
   an air test too (`tapPitchHolds`). Before, the check passed it on the
   assumption that the stopped-spindle refusal had caught it; a touch
   probe's section is exempt from that refusal.
3. The command-line post refuses `--program 0` before it builds the
   program identity. The Haas script no longer reads a stated 0 as 1:
   `progNo()` returns 1 only when the host publishes no number, and
   `oWord()` refuses each number that is not 1-99999.

**Why**

- A tapping cycle (G84, G74) starts and reverses the spindle itself. The
  M5 that the air test writes before the first move does not hold through
  it, so `G84` in an air test turns a spindle that the program states
  stopped and empty (review of PR #5378).
- The first refusals stood in the section preamble. The preamble runs one
  time for each section, so a record after `SECTION` did not reach them.
  The record's own hook has no such position.
- `--program 0` wrote `O00001`: a program with a different identity from
  the one that was asked for. The Prime Directive asks for a refusal.

**Considered and dropped**

- Refuse only the cycles that drive the spindle (G84, G74, and the boring
  cycles G86 and G76 that stop, orient or restart it) and post the drilling
  cycles (G81, G82, G73, G83, G85, G89). Dropped: no canned cycle was
  verified on a Haas control with an empty, stopped spindle, and the review
  asks for a refusal where that is not verified. The cost is that a
  drilling operation cannot be air-tested with canned cycles.
- A counted warning (`message()`) for the cycle refusal. Dropped: the
  command-line post writes the program and exits 0 on a counted warning.
  The other air-test refusals are thrown, and so is this one.
- An upper bound in the command-line post. Dropped: the bound is the
  dialect's (Haas O00001-O99999), and each script keeps its own check.

**Cost to change later**

- To post a cycle in an air test: verify that cycle's spindle behaviour
  from the control's published manual, name it in the list in `haas.cps`
  (`airRefuse` in `onCycle`), and pin it in
  `crates/post/tests/script_probe/air_test.rs`.
