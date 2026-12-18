## #6372 - a Fixture check that skipped a body reads "partly checked"

**Decided (owner, 17 Dec):** when the Fixture check found no collision but did not judge at least one body, it must not read "passed (2 of 3 bodies checked)". It reads "partly checked" with the count, and names each skipped body with the reason. When every body was checked it reads "passed" as before. A collision stays "failed".

**What changed:** a fourth Verdict word, `Partial`, for the Fixture row only. It uses the warning ink of the "did not run" word and its own glyph, not the check mark. The row shows the count once, followed by "Not checked: ghost (no geometry to read)." Commas separate multiple names and their reasons. The playback readout shows "Fixture partly checked (2 of 3 bodies checked)" with the names in its hover. The `get_fixture_findings` tool and the other MCP tools show no body count and no Checks verdict, so they needed no change.

**No change to the post decision:** `Partial` is a ui word. The post gate (`posting::post_hold`) reads the document, never the Checks cache. A test pins that the hold is equal with a skipped body and with none.

**Why:** a green "passed" over a skipped body is a silent over-claim.

**Dropped:** a new Checks row for the skipped bodies (more noise); blocking the post on a skipped body (a policy change that the owner did not ask for).

**Cost to change later:** low. One enum variant and one cause text.
