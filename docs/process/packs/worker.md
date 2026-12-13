# Pack: worker

Read at the task: `work-issue` skill (it names `docs/process/issues.md`,
`pull-requests.md`, `code.md`, `testing.md`), then `gate` for the tests.

1. The lease, then the claim (**Claim before any code**). A claim with
   comments: `issue-claims` skill.
2. A worktree from the latest `main` (**Start from the latest main, on a
   branch of its own**). Never the main checkout.
3. A reported bug: `repro-first` skill before the fix.
4. The fix with its pinning test. Prime Directive: correct output, or a
   visible refusal.
5. `cargo xtask gate quick`, green on the final head. The record of it goes
   in the PR (**A review runs each test one time**).
6. A draft PR with the body lines (**Done on a branch = pushed + PR, never
   merged to main**), the quick pass, then ready (**Every PR opens as a
   draft**).
7. One `coor` line for the result: `ACK <seq> done: #N pr #M`
   (**Line forms**). Release the lease.
8. A change request: fix each blocker and its class in one push (**An open
   change request wins**). Work bigger than the effort label: release the
   issue (**Giving up without a fix**).

Never: a merge, a review of your own work, a force-push, a change of a
process file.
