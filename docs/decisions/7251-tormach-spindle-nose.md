## #7251 - Tormach PCNC 770 / 1100: state the spindle nose, name the head above it

**Decided.** Keep the one-cylinder spindle body and add one optional
machine-file word, `spindle.body_nose_only` (`true` | `false`; anything
else refuses the file by name). When it is `true`, `body_diameter` and
`body_length` state the spindle NOSE only. The fixture check judges the
nose like any stated body. The wider head above it is not stated, so each
op beside workholding on such a machine gets its own coverage line:
"spindle head above the nose not checked against the workholding:
machine '<model>' states the spindle nose only (<ops>) - the tool, shank,
holder and spindle nose were checked". The same gap is in the
verification report and post hold (the not-judged line), in
`get_fixture_findings` (`not_checked`, `check: "spindle head above the
nose"`, so `complete` stays false), and in the NC simulation notes.

The four files with a published source state the nose:
`tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch` (Ø3 3/8 in, 68 mm), and
`tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch` (Ø3 3/8 in, 32 mm),
each with `body_nose_only: true` and a `body_source` free-text key that
names the Tormach documents (manuals 31725 / 32426 / 30625 / 31138, page
9-2; drawings D40284 (31758) and D40283 Rev A (31757)). No other Tormach
file gets a value: no source was found for them.

**Why.**
- The issue's two simple answers are both wrong: a nose alone would make
  the result look complete while the 200 / 250 mm head above it stays
  unchecked (Prime Directive: never look more complete than it is); one
  cylinder around the whole head would refuse legal programs near tall
  workholding, and the head is not round or centred on the spindle, so a
  cylinder is not even a sound envelope for it.
- A stepped body (a list of diameter and length steps) would still lack
  a head step: the head is a box offset towards the column with no
  published height or depth. The step list would add a format and a
  second collision band for no value that we can state today.
- Gauge line: the housing band starts at the holder top
  (`holder_profile`, flute + shank + holder length above the tip). For
  the TTS holders these files default to, the collar's top face is the
  gauge line and it seats on the spindle face
  (`crates/tools/src/holder_library_tts.rs`, #794). So the gauge line is
  the spindle face, the offset is 0, and the published spindle-face
  lengths are stated as they are. A tool with no holder puts the band
  lower (at its shank top), which judges more steel, never less.
- The PCNC 1100 drawing gives 32 mm at the column side. The region from
  the spindle face up to 32 mm is nose or head steel everywhere, and both
  are at least Ø85.7 there, so the cylinder never claims steel that is
  not there; anything higher is covered by the head line.
- Inch files: 3.375 in, 2.6772 in (68.00 mm), 1.2598 in (32.00 mm).

**Dropped.**
- A stepped-body format (above).
- A derived note (for example "every Tormach body is a nose"): it would
  hang on the vendor name, and a user's own file could not say it.
- A "Body is nose only" row on the machine sheet: not needed for safety
  (the coverage line carries it), and it would move the sheet's layout.

**Cost to change later.** A stepped body can replace the word: a file that
states the head step would drop `body_nose_only`, and the line goes with
it. The reader, `fixture_housing::gap_of` and the four files are the only
places to touch.
