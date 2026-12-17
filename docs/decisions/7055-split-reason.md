## #7055 - a multi-file post names its real split

**Decided.** The status line of a post that writes several files is built in
the app (`posting::posted_files_note`) from the split that the post itself
makes (`posting::split_kind`): "one per setup" when Between setups is One
file per setup (and the post is not one file per operation), else "one per
machine and post". Each file is named with its setups, machine and post
(`Mount::label`), and the line ends with the file that the viewer shows and
that the other files are in the same folder. The MCP and script post answer
gets a `split` field (`per_setup` or `per_machine_and_post`).

**Why.** The old line said "one per machine and post" for a per-setup split
on one machine and post, which gave the wrong reason and hid which setup the
second file holds. The split reading is the same `in_force` reading that
`setup_change::split` uses, so the words cannot disagree with the files.
The wording is in the app so that a test pins it without a UI state.

**Dropped.** A file list or selector in the NC viewer: a larger UI change
(a new widget and its tests); the status line now names every file and the
one shown. Carrying the split kind inside each `PostedMount`: it changes a
public struct that many callers build, for the same information.

**Cost to change.** Small: one function and one enum in
`crates/app/src/posting_split_note.rs`; a viewer selector can read the same
`files` later.
