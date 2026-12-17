## #7004 - The app tests build into a few test roots

**Decided.** `camcraft-app` has `autotests = false`. Each test file stays at its path. A file is a
module `f0_<stem>` of one of 10 roots in `crates/app/tests/roots/`, or it has its own `[[test]]`
target (42 files). `xtask` still names a file by its stem. One function (`xtask/src/roots.rs`) turns
the cargo call `--test <stem>` into the root target plus the libtest filter `f0_<stem>::`. Thus one
gate step still runs the tests of one file in one process, and the gate lists, the step names,
`--only` and `gate test` do not change.

**A file has its own target** when a gate list names it (`ISOLATED`, `SLOW_BINARIES`, the example
suites), when it has a known-fail or light marker, when it starts its own test binary by test name,
when it sets process-wide state, or when it uses `crate::` for more than `crate::common`.

**Why.** 709 link targets made 128 GB of link output and about 20 minutes of build.

**Dropped.** Roots that move files into suite directories: open pull requests would conflict. A
`build.rs` that generates the module lists: a `build.rs` change waits for the maintainer. One gate
step for each root: tests of different files would share a process.

**Limits.** `cargo test -p camcraft-app --test <stem>` no longer works for a rooted file. Use
`cargo xtask gate test <name>`. A new test file needs two lines in a root, or a `[[test]]` entry.
The test `roots_tests::each_app_test_file_is_in_exactly_one_target` of `xtask` names the file that
has neither. A pull request that adds a test file and was opened before this change must add the
lines, or `main` goes red.

**Cost to change back.** Delete `tests/roots/`, the `[[test]]` entries, `autotests = false` and
`xtask/src/roots.rs`.

**Link settings.** No profile change. See the pull request for the readings.
