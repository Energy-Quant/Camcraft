## #7321 - Shapeoko 5 Pro: the Grbl 1.1 post refuses its M0 stops by name (also #7322, #7323)

**What was decided.** A new optional machine-file key,
`controller.grbl_control`, states the sender that runs a Grbl 1.1
program. Its one value is `carbide-motion`. The three Shapeoko 5 Pro files
(4x4, 4x2, 2x2) state it. On such a machine the Grbl 1.1 post
(`assets/posts/grbl.cps`) refuses by name each `M0` stop that it would
write: a tool change after the first tool ("the change to T4 is refused
on <machine>: ..."), and a Program stop after an operation (named with
the operation). The refusal is a counted warning, so the app does not
release the program. A one-tool program without a stop posts as before.
Any other value of the key is refused by name at the machine reader and
at the raw engine. The X-Carve files do not state the key and keep the
M0 tool change.

**Why.** Carbide 3D's guide "Supported G-codes"
(https://guides.carbide3d.com/faq/supported-gcodes/) lists M6 as the tool
change of Carbide Motion and M0 as "Program Pause and End". The post's M0
change is therefore not known to resume on a Shapeoko: if Carbide Motion
ends the program there, the operations of the later tools do not run; if
it continues, no M6 asked for a tool change or a length measurement.
Either reading can give a wrong program without a diagnostic (Prime
Directive). A refusal by name is the safe answer that the public sources
support.

**Dropped.**
- Option (a), post `T<n> M6` for the Shapeoko. The same guide ties M6 to
  the Nomad tool length sensor. It does not state what Carbide Motion does
  on M6 on a Shapeoko with no BitSetter, where the Z of the new tool ends,
  or whether the program resumes at the next line. Posting a sequence that
  no public source states would be a guess. A later PR can add a
  `carbide-motion` tool change when Carbide 3D documentation or a run on
  the control states the sequence; the key is the place for it.
- A check of the machine name in the post. A user's own copy of the file
  under another name would lose the refusal; a stated key does not.
- Putting the key in `FACT_KEYS`. As for `controller.g_code_system`
  (#6321), a raw file that states only this key stays raw; the key is
  validated on both doors and read from either.
- Refusing M1 (Optional stop). The guide that the issue cites says nothing
  about M1 in Carbide Motion; this PR makes no claim about it.

**Cost to change later.** Small: the key is one enum with one value; a
documented Carbide Motion tool change replaces the two refusal calls in
`grbl.cps` and the pins in `crates/app/tests/machine/hobby_routers.rs`.
The pinned two-tool Shapeoko golden is replaced by a one-tool golden
(`shapeoko_5_pro_4x4_one_tool.nc`), because a refused program is not a
program to lock.
