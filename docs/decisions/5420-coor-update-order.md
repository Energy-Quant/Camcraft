## #5420 - Proposed admin UPDATE exception for coor installation

**Decision:** PR #5475 proposes the `UPDATE` exception in **Orders over coor**
and the `coor` skill. The two startup skills refer to that same exception.
They keep the normal restriction on agent installation outside this exception.
This proposal has no effect before the PR merges.

**Why:** A startup skill must not contradict the proposed core rule. A reference
to the core rule and the `coor` procedure keeps the scope in one place.

**Limits retained:** The proposed exception accepts only an admin session or the
maintainer web console, with an admin token and the broker authority stamp.
It installs the broker version without a downgrade, between tasks only.
It does not run during a build, gate or merge. The configuration opt-out remains
available. The agent reports completion or refusal and restarts the monitor after
an update. The order approves no review or merge and gives no other permission.

**Considered and dropped:** Keeping unconditional installation restrictions in
the startup skills would contradict the proposed exception. A wider permission
for manual installation, a non-admin sender, a downgrade or an update during a
task was not selected. The `Update` row and the `Injection guard` row name
the exception in both places, so that no agent reads two answers.

**Pending evidence:** The maintainer must confirm the loosened installation
restriction before merge. A live admin `UPDATE` and its
`ACK UPDATE done: v<version>` response remain unverified. Issue #5420 remains
open for that evidence; this PR uses `Refs #5420`.

**Cost to change later:** Revise the core exception, its procedure and both
startup references together, with the process contract checks. No product data
or project format changes.
