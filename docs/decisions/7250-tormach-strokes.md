## #7250 - the Tormach machine files state their slide stroke

**What was decided.** Nineteen of the 23 shipped Tormach files now state
`stroke` on each linear X, Y and Z axis. Each stroke is the `travel` max of
its axis (the `-L..L` form of `assets/machines/AGENTS.md`). The travel in
each file was already equal to the published value in the table of #7250.
The files are the mills (1100M, 1100M+, 1100MX, 1500MX, 770M, 770M+,
770MX, 770MX + microARC 4 left and right, 770MX ML, PCNC 440, PCNC 770,
PCNC 770 Series 3, PCNC 1100 Series 1, 2 and 3) and the routers (24R,
xsTECH, xsTECH Pro). Each file now has a `description` that names its
Tormach document, version and page, from the issue table. The two
microARC 4 files keep their A-axis text and get the same sentence at the
end. `post_engine::shipped_strokes` lists the 19 files in `STATED`. The
1100MX span refusal is pinned by `machine::tormach_span`.

**Left without a stroke, and why.** The 8L, the 15L Slant-PRO and the 15LX
Slant-PRO (kind `lathe`), and the 1300PL (kind `plasma`). They get the
travel source in a `description` and a note that says why no stroke is
stated. `shipped_strokes` lists them in `NO_SPAN_CHECK` and pins the note.

- Lathe: `crates/app/src/machine/lathe_stroke.rs` judges each operation of
  a lathe-kind machine on the posted path, with X read as the signed radius
  from the spindle axis, against `travel`. `check_ops` then adds no lathe
  operation to the set-up span (`crates/app/src/machine/mod.rs`, the
  `!lathe_judged` branch). So no span check reads a lathe stroke. A stroke
  there would be a number that nothing reads. The X reading (radius or
  diameter) thus cannot refuse a legal program today. If a later change
  runs the span check on a lathe, it must first decide the X reading, and
  then state the stroke.
- Plasma: `check_plasma_ops` (`crates/app/src/machine/plasma.rs`) judges
  each position against `travel` and does not call `check_span`. So a
  stroke would not be read.

**xsTECH Pro.** The Tormach documents do not agree (issue note 3). The
file keeps its smaller values: X 10.2, Y 7.9 and Z 6.3 in (the 160 mm
figure). A stroke that is too short refuses too much, but it never lets a
wrong program pass.

**PCNC 1100 Z (review of e117fdac).** The PCNC 1100 manuals (30625,
31138, UM10349) print Z 16.5 in. The current Tormach PCNC 1100 technical
specifications page prints 16.25 in. The three files now keep the smaller
value, as for the xsTECH Pro: Z travel and stroke are 16.25 in, and each
description names both sources. `tormach_machines.rs` pins 16.25 in. The
travel thus also gets shorter by 0.25 in: a program that reaches past
16.25 in of Z is refused, which is the safe side.

**Published lengths are pinned.** `shipped_strokes` has a table of the
published X, Y and Z inches of each of the 19 files (`TORMACH_INCHES`). A
change of travel and stroke together in a file then fails a test.

**xsTECH.** The stroke is the working area of UM10759 (X 8.6, Y 6.3,
Z 2.4 in). The header of `crates/app/tests/tormach_routers.rs` no longer
says that no xsTECH manual exists.

**Dropped.**
- A stroke on the lathes and the plasma table, for a uniform list: no
  check reads it, and a stated value that nothing reads suggests a check
  that does not run.
- The specification-sheet values of the xsTECH Pro (longer X and Y): they
  could let a program pass that the shorter manual value refuses.
- The PCNC 1100 manual Z of 16.5 in, for the same reason.

**Cost to change later.** One key on each axis, one phrase in the
description, and one line in `STATED` (or `NO_SPAN_CHECK`) for each file.
