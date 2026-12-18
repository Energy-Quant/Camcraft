## #7049 - each file of a split Klartext export gets its own program name

**Decided.** When the Heidenhain Klartext post writes one file per mount (One file per setup,
or setups on different machines or posts), file k is program k. A stated number counts up
(203, 204), as the one-file-per-operation export (#111) already does. Without a number, file 1
is CAMCRAFT and file k > 1 is CAMCRAFT<k> (CAMCRAFT2, CAMCRAFT3). BEGIN PGM and END PGM of one
file carry the same name. A count past 9999 is refused by name before a file is written
(`program 2 would be number 10000, past O9999 - state a lower program number`). One file and
the first file keep their names. The Post page row "Program name on control" shows the map
before the export (`203 (Setup1), 204 (Setup2)`), from `posting::posted_program_names`, which
uses the same index rule (`mount_program_index`) as the export.

**Why.** Two files with one name cannot be told apart on the control by the program heading
(the issue's finding). The count-up rule is the rule that
the per-operation export uses, so one rule numbers every split Klartext export. The typed
number stays the name of the first file; the further names follow from it by a stated rule
that the Post page shows. A name of digits, and CAMCRAFT followed by digits, are valid TNC
program names.

**Dropped.** The setup name as the program name: a setup name can hold characters or a length
that a TNC name cannot hold, so it must be changed, and that is a silent change of a name the
user typed. A count-up for the ISO posts (Heidenhain ISO, Fanuc and the others): their posted
text does not change in this issue; each split file still carries the document's number. A
user's own copy of the Klartext script (a post file, not the built-in entry) is not
recognised, so its split files keep index 1.

**Cost to change.** Small. One index function, one line of the post script, one map function.
