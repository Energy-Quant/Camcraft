# #6194: a review does not run the light lane

Chosen: the light lane (`cargo xtask gate light`) is no longer an evidence
row of a review, and no PR to `main` needs its result. The command stays.

Why: the maintainer ordered it on 2026-12-08 ("Drop light tests"), to make
reviews faster. He accepts that a defect that only a light twin shows is
found at the cut and not at the review.

Also removed with it, because they only fed that row: the fixed report row
of `PR-reviewer.md`, its pinning test, and the author's light run of the
`work-issue` skill.

Not changed: a side branch sub-PR still runs the light lane
(`docs/process/issues.md`, **Side branch**). That is a gate of the author on
a branch that has no post-merge run, not a review row. The stricter reading
holds until the maintainer says otherwise.
