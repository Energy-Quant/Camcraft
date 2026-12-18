## #7257 - Lower the boundary ratchet baseline to the measured counts

**Decided:** `xtask/boundary-baseline.txt` takes the counts that
`cargo xtask boundary` measured on `main` at `f8f440d27`, written by
`cargo xtask boundary --lower`: `flecs_ecs_lines` 108 -> 105 and
`history_execute_sites` 297 -> 295. The other counters were already equal
to the measure and stay. No counter goes up.

**Why:** the ratchet is only tight when the baseline equals the measure.
With slack, a new bypass of the front end can land without a red gate until
the slack is used up.

**Dropped:** leaving the slack in the baseline (it lets the counts rise
again unseen), and editing numbers by hand (the `--lower` flag writes only
the counts that fell, from a real measurement).

**Cost to change later:** none. The next fall is lowered the same way; a
rise still fails the quick gate.
