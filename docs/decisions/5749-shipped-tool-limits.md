## #5749 - Shipped machine files state a tool number limit only where a public source gives one

**Decided.** `tooling.max_tool_number` is now stated on the shipped Tormach
PathPilot mills and routers on the Tormach mill post (1000, including `tormach-24r`), the shipped PathPilot lathes (99) and, as before, the
Fehlmann Picomax 55 (254). Each other shipped machine leaves it unstated.
A test (`crates/app/tests/machine/shipped_tool_limits.rs`) pins each value,
and pins that no other shipped file states one.

**Sources.**
- PathPilot mills and lathes: Tormach, "PathPilot Post Processor Guidelines",
  Mill knowledge base (page updated 8 Jan 2024): "The number of tool offsets
  for mills is 1000" and "The number of tool offsets for lathes is 99".
- Fehlmann Picomax 55: the value of #5614 (254), unchanged.

**Why.** A limit that is wrong refuses a valid program (Prime Directive: a
refusal must be right). A missing limit keeps today's behaviour. So a limit
with no public source stays unstated ("ABSENT IS NOT ZERO").

**Left unstated, and why.**
- Haas (all eight files): public pages state a tool offset page of up to 200
  (Setting 90), but not the highest tool number that a call accepts. The
  umbrella of a classic and a next-generation control is not settled.
- LinuxCNC (two files): tool numbers run to 99999 in its documentation; its
  1000 is a pocket limit, a different value (`number_of_tools`).
- Mach4: the default tool table holds 99 tools, and a profile can change it.
- TinyG, Grbl, grblHAL, FluidNC: no tool table. TinyG's public text names a
  range for its successor firmware only.
- Siemens 810M (EMCO VMC 200): the manual has a T-word section, but the range
  was not read.
- Doosan DNM, Makera Carvera, Mach3-style files, EDM and generic files: no
  public statement found.
- Tormach 1300PL plasma: its post writes H1 for each torch whatever the
  library tool number is. A limit of 1 would refuse a torch numbered above 1.
- Tormach files without a post key (`tormach-pcnc770` and the PCNC 1100
  series): the control is not named in the file, so no limit is stated.

**Dropped.** Taking the four limits that the shipped post scripts already
hold (`assets/posts/*.cps`) as a source: a post script is our own code, not a
public control manual.

**Cost to change.** One number in a machine file and one line in the test
table. The refusal that acts on the value for every post is #5737.
