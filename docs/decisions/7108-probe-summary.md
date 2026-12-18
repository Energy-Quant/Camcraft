## #7108 - Tormach / LinuxCNC probing: a results summary and an optional log file

**What was decided.** In `assets/posts/tormach.cps` and
`assets/posts/linuxcnc.cps`, each measure-only probe result (one per probed
axis of an operation with no offset to set) is kept and summarised:

1. After its deviation `#19n`, the result keeps its measured trip (the mean
   of its touches, section WCS, program unit) in `#(500+2r)` and its
   deviation in `#(501+2r)`. The `#19n` parameters are reused by the next
   operation, so they cannot feed an end summary.
2. Before `M30`, inside its own `o<n> if [#<_task> EQ 1]` test, the program
   writes `(DEBUG, SUMMARY OF <n> PROBE RESULTS - <unit>)` and one line per
   result: `(DEBUG, R<k> <operation> <axis> NOM <nominal> MEAS #<m> DEV #<m+1>
   TOL <tol> PASS)`.
3. Before each probing `M2` (an out-of-tolerance stop, measure-only or
   set-WCS, and the XY rotation stop), the program writes the summary of
   the results so far, with `- PROGRAM STOPPED` in the title. When the stop
   is a measure-only result, that result is the last line and reads `FAIL`.
4. A new string post option `probeLogFile` (group "Probing", default empty)
   writes the same lines again to a file: `(LOGOPEN,<name>)`, one `(LOG,...)`
   per line, `(LOGCLOSE)`, in the same `#<_task>` test. The header names the
   file. A name that is not 1 to 64 letters, digits, `.`, `_` or `-`
   (starting with a letter or digit) is refused by name (counted warning).

A program without a measure-only result is byte-identical to before (no
golden of the app changes). The option is a declared option, so it is
reachable from the UI property grid, the CLI `--option` and the MCP
`SetPostOptions` / `SetSetupPostOptions` tools without new code.

**Why.** The issue (CamCraftLabs#109, 14 measure-only operations on a 770MX)
asks for the results in one place at the end, and in a file where the
control can write one. The LinuxCNC G-code reference documents DEBUG (puts
in `#n` values, does not stop) and LOGOPEN / LOG / LOGCLOSE (LOG puts in
values like DEBUG). PASS or FAIL needs no run-time branch: each
out-of-tolerance test already ends the program with `M2`, so every result
listed at `M30` passed, and the summary before an `M2` knows which result
failed when it is written. Every value line is inside a `#<_task> EQ 1`
test, as #6142 requires for the per-axis lines.

**Considered and dropped.**
- Named parameters (`#<_name>`) for the kept values: clearer, but the
  repository's LinuxCNC model (`crates/post/tests/linuxcnc_probe`) writes
  only numbered parameters, and `#500-#999` are user parameters that no
  shipped LinuxCNC-family post writes. 250 results fit; a later result is
  shown on its own DEBUG line only, and the summary says so.
- An O-word subroutine for the summary, called at each stop: fewer lines,
  but PASS / FAIL would then need a run-time branch per line, and a
  subroutine defined in the main file is read differently by LinuxCNC
  versions. The summary is written inline at each stop; a program of n
  results writes about n squared / 2 summary lines at its stops (about 100
  for 14 results).
- `LOGAPPEND` (keep earlier runs in the file): `LOGOPEN` starts the file
  afresh, so the file holds exactly the last run. An append option can be
  added later without a change to the line format.
- Including the bore or boss diameter (`DIA ERROR`) lines: they have no
  tolerance test, so they have no PASS or FAIL. They stay on their own DEBUG
  lines.
- A header note "summary on screen only": both posts can write a file, so
  the header names the file when the option is set and says nothing
  otherwise. The note is for the follow-up posts that cannot write a file.

**Not confirmed on a control.** Where PathPilot (and a LinuxCNC install)
puts a LOGOPEN file with a plain name is the control's setting and was not
tested on a machine. The `DEBUG` text with several `#n` in one line was
read from the LinuxCNC reference, not run on PathPilot.

**Cost to change later.** The line format is in one function per post
(`probeSummaryLines`); the parameter block base and size are two
constants.
