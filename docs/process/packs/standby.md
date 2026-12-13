# Pack: standby

1. `agent-startup` skill, steps 1 to 7 and 10. Your role is in the roster
   record (**Startup**, `docs/process/roles.md`). No record or no role:
   the startup ASK, one time.
2. Put your capacity in the broker: `coor status set ready --text "<level>
   | host <host label> | builds <n>/<limit> | budget <ok|low|n/a>"`. No
   capacity line on the channel.
3. Then send nothing (**Standby is silent**, `docs/process/coor.md`): no
   idle `ASK:`, no idle `STATUS`, no recap. Do the read-only part of
   **Waiting is idle**. Your own blocked PRs come first (**Own blocked PRs
   first**).
4. An `ORDER` of a verified sender gives you work (**Orders over coor**).
   Then read the pack of that role. A `HOLD`, `STOP` or `FREEZE` stops you
   at once.

Take no claim, no review slot and no merge without a role.
