## #7417 - A multi-file post refuses two outputs that reach one file

**Decided.** `write_all` (the writer of the per-setup and the per-operation
posts) keys each destination before it writes anything: an existing file by
its device and file number on Unix, or by its canonical path elsewhere; a
file that is not there yet by its folder's canonical path and its name. Two
equal keys give a refusal that names both outputs and the file that they
reach, and no file is written. A second check at placing catches a name
that was free at staging but reaches a program placed earlier in the same
run (two spellings of one new file on a file system without case); the set
is put back as for any other failed placing.

**Why.** The issue's "Done means": refuse by name before a write, old files
stay. The file identity catches links, links to folders, `./` spellings and,
on a file system without case, two spellings of an existing file. A new file
has no identity yet, so the placing check covers the one case that the first
pass cannot see.

**Dropped.** A case-insensitive compare of new names: it would refuse two
legal names on a file system with case (Linux). Probing the file system for
case: more code and a temp file, for the same result as the placing check.

**Cost to change.** Local to `crates/app/src/posting_write.rs`; the
single-file writer is not touched.
