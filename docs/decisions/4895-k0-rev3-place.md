## #4895 - K0 revision 3 lives in docs/design/, next to the K0 record

**Decided.** The K0 revision 3 design is a new file on `main`:
`docs/design/path-kernel-k0-rev3.md`. The folder `docs/design/` is new.
The document says which parts of the K0 record it replaces (its section
11). The K0 record itself stays as it is.

**Why.**

- The K0 record (revision 2) is `## #4024` in `RECOMMENDED.md`. An issue
  branch never edits `RECOMMENDED.md` (`docs/decisions/README.md`).
- The record `## #4325` (path kernel delivery) set the pattern: a new
  record that names the parts of K0 that it replaces, read next to it.
- `side/path-kernel` has no K0 design file, and that branch takes no new
  sub-PRs (**Side branch**).
- `docs/` has no folder for design documents. The long plans are loose
  files at the top of `docs/`. A folder keeps later revisions and the
  designs of other kinds in one place.
- A design of this size (stages, controls, build order) is too long for a
  decision entry, which the cut gathers into `RECOMMENDED.md`.

**Dropped.**

- A decision file `docs/decisions/4895-k0-rev3.md` with the whole design:
  the cut would move it into `RECOMMENDED.md` and delete the file, so the
  code PRs could not cite a stable path.
- A loose file `docs/PATHKERNEL-K0-REV3.md`: it works, but it adds one more
  loose file to the top of `docs/`.
- An edit of the K0 record in `RECOMMENDED.md`: not allowed on a branch.

**Cost to change later.** Low. A move of the file needs a search for its
path in the code comments and the issues.
