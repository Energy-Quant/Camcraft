## #5346 - `cargo xtask release-notes` writes RELEASE_NOTES.md, CHANGELOG.md rows, and known issues

**Decided.** Added `cargo xtask release-notes --version X.Y.Z [--from <ref>] [--to <ref>] [--repo <owner/repo>] [--cut-list <N,M>] [--date <YYYY-MM-DD>] [--cut-line <text>] [--dry-run]` in `xtask/src/release_notes.rs` and `xtask/src/release_notes_fmt.rs`.

- Merged PRs are collected from `git log --first-parent --merges <from>..<to>` (`Merge pull request #<N> ...`, defaulting `--from` to the newest `v*.*.0` tag that is in the history of `--to` and older than `<version>`). A range whose start is not an ancestor of its end (reversed, diverged, unrelated, or an unknown ref) is refused with a named error.
- PR metadata is read through `gh pr list --state merged --limit 500 --json number,title,body`, with per-PR `gh pr view <N> --json number,title,body` fallback if a merged PR in the range is older than the 500 most recent PRs. A missing `gh` binary returns a clean error without panicking.
- Each `CHANGELOG.md` row uses the PR body's `Changelog:` line (skipping the row when `Changelog: none`), or falls back to the merge commit's subject when no `Changelog:` line is present. Any existing `Unreleased` rows in `CHANGELOG.md` are promoted to `<version>`.
- Open `P1` and `P2` issues are read via `gh issue list --state open --search label:P1,P2 --limit 200 --json number,title,labels`, excluding any issue in `--cut-list` or carrying the `cut-list` label.
- `RELEASE_NOTES.md` prepends (or replaces the top section, only when the complete version token of its `# CamCraft <version>` header equals `<version>`) and validates the result with `release_bump::check_notes`.

**Why.** Keeps `xtask` free of new dependencies (using the existing `json` and `exec` modules), batches the common PR fetch into one `gh` call while still supporting arbitrarily large ranges via `gh pr view`, and makes re-runs idempotent on both `CHANGELOG.md` and `RELEASE_NOTES.md`.

**Dropped.**
- Calling `gh pr view` once per merged PR unconditionally: ~200 sequential subprocesses per cut would add avoidable latency.
- Calling GitHub REST/GraphQL directly or parsing without `gh`: forbidden by the issue's `gh`-only constraint.
- Replacing `RECOMMENDED.md` or `.claude/skills/release-cut/SKILL.md` in the same PR: `decisions` already handles `RECOMMENDED.md`, and keeping `SKILL.md` untouched avoids conflicting with sibling cut-speed PRs (#5349, #5364).
- The `closingIssuesReferences` field of `gh pr list` / `gh pr view` (review of PR #5470): gh 2.45 and 2.46 refuse it, and the repository names no minimum gh version. Both calls use one field list (`PR_JSON_FIELDS`), and issue references come from the PR body: the GitHub closing keywords (`close[sd]`, `fix[es|ed]`, `resolve[sd]`) and `Refs`, with or without a colon. An issue that is linked only in the sidebar of the PR, with no keyword in the body, is not listed; the PR number is always in the row. Catching the unsupported-field error and retrying was dropped: two contracts for one result.
- Refusing a `RELEASE_NOTES.md` that has a section for `<version>` below the top: `--dry-run` for a historical release runs against the current file and must keep working. Every non-matching section is kept as it is.

**Cost to change.** Three new modules (`xtask/src/release_notes.rs`, `xtask/src/release_notes_fmt.rs` and `xtask/src/release_notes_range.rs`, split off to keep each file under 400 lines) plus their tests; CLI dispatch is one line in `xtask/src/main.rs`.
