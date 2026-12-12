## #6127 - An unnamed generate goes on past a refused operation

**What was decided.** `generate` with no name (MCP, both the in-process
tool and the stdio background lane of `camcraft-cli mcp`) and
`cam.generate()` in a script try every operation in program order. A
refused operation is noted and the next one is generated. When any was
refused, the call still fails. Its error has one line per refused
operation (the same `<name> - <reason>` text as before), then, if any
operation was generated, one line `generated: A, B`. One refusal with
nothing generated gives exactly the text it gave before.

**Why.** The issue asks for every operation to be generated and each
refusal reported. Stopping at the first refusal left later operations
never generated, and the post then named one of those instead of the
operation that failed. The call stays an error so a script or an agent
cannot miss a refusal, and a job script with a refusal stays failed.

**Safety.** No generator, toolpath or post rule changes. A refused
operation has no toolpath, so the post still refuses the program. An
operation generated past a refused one reads the stock that was really
left. Its stamp digests the program ahead (#2439), so it goes stale
when the refused operation later gets a path, and the post refuses it
until it is generated again. The pin test asserts this.

**Known limit.** On the background lane, a "discarded: the operation
changed while it generated" or "the operation no longer exists" answer
still ends the call. The refusals and generated names collected before
it are not in that answer. The generations that already landed stay
real and undoable, and `get_job` shows them.

**Dropped.** A success reply with a `refused` list: a refusal would then
read as success to a script. Fixing only `v_generate`: `camcraft-cli
mcp` runs `generate {}` on the background lane, which stopped the same
way.

**Cost to change later.** The text is built in one place,
`script::generate::outcome_text`, which both lanes use.
