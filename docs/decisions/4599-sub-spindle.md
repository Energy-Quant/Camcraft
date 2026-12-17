## #4599 - Sub-spindle lathes, and how multi-spindle and multi-turret turning fit CamCraft

**Decided:** turning stays in the existing lathe family, setups, stock carry and rotary chain. Work spindles and
channels are data in the `.mch` tree. Each spindle stage is a setup on a stated work spindle, linked by a transfer
operation. Channels sync through barriers with ids, checked before any M number is written. #4599 is the first stage:
the sub-spindle, the transfer and the carry.

**Why:** CamCraft already ships 2-axis turning, C-axis live tooling, setups that carry stock, an axis mirror and a
transfer record. A parallel turning system would duplicate them.

**Dropped:**
- a list of stages inside one setup (it would duplicate `relative_to`, `stock_source` and the carry, and leave the
  sub-spindle without a WCS);
- a transfer as a side effect of the part-off (it could not carry its own sequence or be refused by name);
- pairing waits by M-code number (a crossed order deadlocks; a reused number lets one path pass early);
- a lathe-only mirror (`invert.rs` is extended instead);
- balanced turning before a timed check exists.

**Cost to change later:** the work-spindle and channel parts of the `.mch`, the setup `spindle` field, the transfer
operation, and the `CHANNEL`/`SYNC` records of the `.cnc` format become file data.

## 1. Decision in one line

Turning is in scope. CamCraft already ships it (`README.md:5-6`: "milling machines and lathes"; turning rows in
`CHANGELOG.md` since v0.8.0). The work extends the existing lathe family, the existing setups and stock carry, and the
existing rotary chain. It adds no parallel turning system.

## 2. What exists

- **Operations:** Facing, ProfileRough, ProfileFinish, GrooveRough, GrooveFinish, Part, Threading, Chamfering,
  TaperTurning, MultiPassTurning, FormTurning, BoringTurning (`crates/app/src/operation/kinds.rs:2315-2502`); on-centre
  drill (`lathe_voice.rs`); cross drill (`operation/cross_spindle.rs`); radial C-axis live tooling, indexed and
  continuous (PR #860, PR #2103). #33 still owes axial and face live-tool stations and G12.1 polar interpolation.
- **Generator:** `crates/motion/src/turning/`. A lathe toolpath is a `cl::Toolpath` on one meridian half-plane. Lathe
  meaning comes from stream PARAMs (`ToolOrientation`, `LiveTool`).
- **Machine:** `Kind::Lathe`, `Kind::MillTurn` (`crates/post/src/machine/kind.rs:37-40`). `Machine.spindles` counts every
  head that carries a spindle, a milling head included (`def.rs:186-195`). No shipped file has two work spindles.
- **Setups and carry:** `setup_relative::transform_between` (#316), `stock_source` (#320), setup `order` (#3447),
  `workholding_max_rpm` per setup (#1031), `stock_sim_carry` with `CarriedField` and `LatticeTurn` (an exact signed
  permutation). A lathe carry is refused by name today (`stock_sim_carry.rs:25-31`; #321 closed with that refusal).
- **Transfer:** `Record::Transfer{from,to}` (`post/src/post/cnc.rs:52`), by 1-based head order. The engine calls
  `onPartTransfer` (`engine.rs:479-491`). The default hook writes a comment; no lathe post defines a real one.
  The program gate refuses `Part{bar_transfer: true}` unless the machine states two spindles
  (`app/src/machine/mod.rs:228-230`).
- **Mirror:** `post/invert.rs` (#374) mirrors an axis before the script sees it and swaps G2/G3 and G41/G42. It refuses
  an inverted Z, threading cycles and C live tooling.
- **Posts:** `fanuc-lathe.cps`, `tormach-lathe.cps`: long-hand roughing, G76 and G32/G33, C live tooling on Fanuc, nose
  compensation in the computer (control G41/G42 refused).
- **Simulation:** a revolved sweep on the field stock about a stated `LatheAxis` (`crates/sim/src/stock_sim/field_lathe.rs`).
  A second spindle uses the same kernel about its own axis. The two spindles hold different pieces, so the material
  simulation can run one channel after the other.

## 3. Missing, by machine class

| Class | Missing |
|---|---|
| Sub-spindle lathe | work spindles with ids; a setup on the sub-spindle; the pick-off transfer in order; the carry of the kept piece with its C phase; the Z mirror on the sub-spindle; post words |
| Y-axis lathe | Y-axis milling off the meridian; G07.1 cylindrical interpolation (new issues). Axial and face stations and G12.1 stay with #33 |
| Twin-turret lathe | channels; barriers between channels; one owner for each spindle and axis between barriers; tools for each channel; a post interface for more than one stream |
| B-head mill-turn | a rotary chain for each (channel, stage) on the #4597 solver |

## 4. Architecture

### 4.1 Machine: work spindles and channels are data

- **Work spindle.** A part with `turns_part: true`, a stable `id`, its own limits (speed, power), its C sense (#2103)
  and its Z sense (whether the control mirrors Z, or the post negates it). Its linear axis (for example a second Z) is
  named in the file. The axis letter is machine data; the post refuses a letter that collides with an incremental
  address of its dialect (W and U in FANUC G-code system A).
- `machine.workSpindles[]` lists them for the script. The transfer record names work-spindle ids, not head ordinals.
- **Old files.** On a lathe the one head is the work spindle. `spindles` keeps its meaning, so old documents give the
  same gate result.
- **Transfer gate.** A transfer is refused when the machine states no second work spindle. The "unstated checks
  nothing" law does not apply to a transfer.
- **Channel** (twin turret, stage 3). A stated group of axes with a turret. Each channel has its own `tool_count`;
  tools are numbered inside a channel (T0101 on the upper turret is not T0101 on the lower one). Station orientation
  and live drive stay on the tool or holder (`ToolOrientation`, `LiveTool`). A file with no `channels` key has one
  channel.
- **B head** (stage 4). The #4597 solver takes two rotaries. A B head with C1 on the main spindle and C2 on the
  sub-spindle has three in the tree, so the chain is chosen for each (channel, stage): B + C1, or B + C2. A follow-up
  to #4597 states this before B-head work starts.

### 4.2 Document: each spindle stage is a setup

- A setup gets `spindle: <work-spindle id>`. The stage-2 setup is `relative_to` stage 1. Its `part_alignment` is the
  flip; its `stock_source` is "previous"; G54/G55 come from each setup's `work_offset`. Nothing in `SetupDef` becomes a
  list.
- **The transfer operation** (Turn family) links the two setups. It is its own operation, not a side effect of the
  part-off.
- **Legacy flag (revision 3).** `Part{bar_transfer: true}` is not migrated. It stays a stream intent
  (`PART TRANSFER 1 2` after the cut), so old files load and post as before. The editor does not offer it on a new
  Part operation; an operation that has it keeps it. Why: an old file has no stage-2 setup, so a migrated transfer
  would have no `to_setup` and its own door would refuse it. A migration that makes a setup would guess the flip and
  the work offset.
- Each change is an undoable command with its MCP tool. A command refuses an operation that names a spindle or channel
  the machine lacks, and the gate refuses it again after a machine change.
- **Conditional version step (v104).** A project file that states a setup's `spindle` or holds a Transfer operation
  (with or without its `part_off` cut) says v104; every other file keeps the version it would write without them
  (`PROJECT_VERSION`, v88 since #4627). Older readers refuse a v104 file by its version, so none can drop the key and
  post a sub-spindle setup on the main spindle, or drop the hand-off. This build reads a v104 file as the
  `PROJECT_VERSION` shape plus these keys (and any v86, v89, v90, v91, v93, v94, v95, v96, v97, v98, v99, v100 or v101 records it holds). The step was first an unconditional v85; #3194 then made v85
  unconditional and #3406 took v86, so the step moved to v87 and became conditional like #3406's; #3490 then made
  v87 the unconditional rung, so the step moved to v88; #4627 then made v88 the unconditional rung, so the step moved
  to v89; main's conditional steps v89 (#3592, trunnion mount), v90 (#4303, contour finish) and v91 (#4596, model
  groups) then took those numbers, so the step moved to v92, above all three; main's v93 (#4719, pocket retract feed)
  then stood above it. A save writes the highest step a file holds, so a file with a stated spindle and a retract
  feed said v93, and a reader whose newest step is v93 would open it and drop the spindle. The step moved to v94,
  above every other conditional step again (test
  `a_spindle_file_that_also_holds_a_retract_feed_says_the_sub_spindle_step`). Main's v94 (#1449, "pre-drilled only")
  then took that number, so the step moved to v95 (test
  `a_spindle_file_that_also_asks_pre_drilled_only_says_the_sub_spindle_step`). Main's v95 (#4670), v96 (#5985), v97 (#5455), v98 (#4718),
  v99 (#6132), v100 (#6509) and v101 (#5172) then took or passed those numbers. Main gave v102 to #7127 (the
  manual-load tool), and the #5626 branch records v103 (the ramp limit), so the step moved to v104, above all of
  them in any merge order (test `a_spindle_file_that_also_holds_a_manual_load_says_the_sub_spindle_step`).
  Compile-time assertions keep it above
  `PROJECT_VERSION` and every other conditional step.

### 4.3 The pick-off sequence, in order

1. Synchronise the spindle speeds, and the C phase if it is stated.
2. Move the sub-spindle to the grip Z.
3. Clamp the sub-spindle chuck.
4. Optional: a push-off or torque-skip seat check.
5. The part-off cut, inside the transfer (revision 3: the transfer owns the cut, see below).
6. Optional: a sever check (sub-spindle withdraws under a torque limit).
7. Withdraw.
8. Unload to the part catcher (the `bar_unload` signal), if used.

- Each step is a stated parameter, or the machine file says that it is not used. A required step that is not stated
  is a refusal.
- The words come from the public FANUC multi-path and spindle-synchronisation chapters. The chapter is cited at each
  word.
- **The machine words are machine data (revision 4).** The codes for spindle sync on and off, phase sync (and the
  address of its angle), chuck clamp and unclamp, the push-off or torque-skip check (seat and sever) and the part
  catcher are stated in the `.mch`: an optional `transfer` block on the work spindle (`sync_on`, `sync_off`,
  `phase_sync`, `phase_address`, `clamp`, `unclamp`, `torque_skip`, `catcher`). They are not written into the post. A
  step that is used and whose code the file does not state is refused by name, never written as a comment or a guess.
  Shipped machine files state no real builder codes; tests use made-up numbers. Why: these codes differ from one
  machine builder to the next on the same control, so a post constant would be wrong on most machines, and machines
  are data in CamCraft.
- Both setups mount the same machine file. A stage-2 setup on another machine is refused by name (b2).
- **The cut (revision 3, b3).** A transfer may state its part-off cut (`part_off`: the parting numbers of a Part
  operation). The transfer then generates that cut with the Part law and its blade, in one section: steps 1-4 before
  the cut, steps 6-8 after it. A transfer that states no cut hands over a part that is already free. Why: the
  sub-spindle must grip before the cut and withdraw after it. Two operations in a row could be reordered or split by
  an edit; one operation cannot.
- **C phase** is a transfer parameter: phase sync on or off, and the angle. If stage 1 left stock that is not round
  (live milling) and the phase is not stated, the stage-2 milling and the carry are refused by name. When the flip is
  about X, the sub-spindle C runs the other way; the C sense law of #2103 applies.

### 4.4 Carry of the kept piece

- Only the kept piece moves; the bar remnant stays in the main spindle (`PartKerf` names the kept piece). The carried
  field is cut at the kerf plane, on the kept side, then flipped and shifted with `LatticeTurn` (exact, never
  re-sampled).
- The Z offset is the pick-off Z minus the grip length, from the chuck face (z = 0 in `sim::chuck`).
- The sub-spindle chuck is an existing accessory (`ThreeJawChuck` or `ColletChuck`), bound to the stage-2 setup with
  `fixed: false`. Jaw clearance is judged on those shells.
- Refused by name: a part-off that does not cut through (a diameter > 0 at the end); a grip ≤ 0; a grip longer than the
  piece; no chuck bound to the stage-2 setup; a non-round piece without a stated C phase (4.3).
- The carry replaces the #321 refusal only when it works, with its own decision entry.

### 4.5 The Z mirror on the sub-spindle

- `invert.rs` is extended, not copied: an inverted Z in the G18 plane, for each setup.
  - swap G2/G3;
  - mirror the imaginary tip orientation number (precedent: #650);
  - keep the thread hand by choosing the spindle direction (M3/M4);
  - apply the C sense of #2103.
- Whether the control or the post mirrors Z is the work spindle's Z sense (4.1).

### 4.6 Channels and barriers (stage 3)

- **Barriers.** A sync is a stream record `SYNC <id> <channel list>`. Waits pair by barrier id, never by M-code number.
  Before posting, the post engine checks:
  1. each id occurs exactly once in each listed channel, and in no other channel;
  2. for each pair of channels, the shared barriers occur in the same order (the program-order graph has no cycle);
  3. each listed channel has a stream. An empty channel gets a stream with only its waits and the end code, or is
     removed from every barrier; a wait whose partner has no stream is never written;
  4. only after these pass, the post assigns M numbers from the machine's stated range, and refuses by name when the
     range is used up. Three paths use the manual's path-list word.

  Each refusal names the barrier, the channel and the operation. The check is in `camcraft-post` (`post/sync.rs`); app
  re-exports it.
- **Ownership.** Between two barriers, each work spindle and each axis has exactly one owner channel. Only the owner
  writes S, the spindle M-codes, or moves that axis. A change of owner happens only at a barrier. Balanced or pinch
  turning is refused by name until a timed check exists. Turret-to-turret collision is out of scope; the barrier rule
  is the only guard, and the documentation says so.
- **Post interface.**
  - `CHANNEL <n>` and `SYNC` records, with a `.cnc` format version bump (v1 stays one stream).
  - `machine.channels[]`.
  - One script run for each channel, each with its own output file and name.
  - A manifest flag `multiChannel = true`.
  - Refused by name: a program with more than one channel or a transfer, when the script has no flag, no `onSync`, or
    no real `onPartTransfer`. A transfer is never posted as a comment.
- **Production overlap.** The document is the route of one part. The schedule of each channel in the post may overlap
  stage k of part n with stage k−1 of part n+1, with stated start-up and last-part programs (a sub-spindle that holds
  no part). The barrier model allows this.

### 4.7 Code shape

- New code goes in new files: `machine/work_spindle.rs`, `machine/channel.rs`, `post/sync.rs`,
  `operation/transfer.rs`. `def.rs`, `schema.rs`, `cnc.rs`, `engine.rs`, `posting.rs` and `kinds.rs` are past 400
  lines and only get their hook lines.
- Every failure is a `Result` with a named reason. No `unwrap`, `expect` or `panic!` outside tests.

## 5. Order

1. **#4599, sub-spindle** (in four PRs, each `Refs #4599` until the last):
   - a. work spindles (4.1) and the transfer gate;
   - b. the stage setup (b1), the transfer operation with its sequence (b2, 4.2, 4.3), the part-off cut inside the
     transfer (b3); the legacy flag stays (revision 3);
   - c. the carry (4.4);
   - d. the Z mirror (4.5) and `onPartTransfer` in `fanuc-lathe.cps`.
2. **New issues:** Y-axis milling, and G07.1 cylindrical interpolation (each citing #4599). Axial and face stations and
   G12.1 stay with #33.
3. **Twin turret:** channels, barriers, ownership, the post interface (4.6).
4. **B-head mill-turn:** on #4597, after its (channel, stage) follow-up.

## 6. Tests

Expected values come from closed form or from the public FANUC manual, never from CamCraft output.

| Stage | Test |
|---|---|
| a | the transfer is refused with no second work spindle; an old lathe file reads with one work spindle and the same gate result; a W axis letter refused on a system-A post |
| b | each refusal of 4.3; the legacy flag loads and posts unchanged; a one-spindle lathe gives byte-identical goldens for every shipped lathe and mill-turn post |
| c | the carry offset in closed form for a cylinder; an unsevered part-off; a grip of zero; a grip longer than the piece; no chuck; the C phase refusal on a milled stage 1 |
| d | a flipped arc (G2↔G3 in G18, by hand); the tip orientation and the thread hand after the flip; a pick-off outside the sub-spindle travel; inch units (G20, pick-off Z and sync speed scaled) |
| 3 | an empty channel; an unpaired wait; two barriers in crossed order; a barrier number used twice; a barrier on three paths; an ownership change without a barrier |

## 7. Sources (public only)

- FANUC lathe operator manuals (public editions): the multi-path control and waiting M-code chapters, spindle
  synchronisation, G07.1 cylindrical interpolation. The chapter is cited at each word when it is used.
- ISO 6983-1 (RS-274) for the base words.
- Machinery's Handbook, turning chapters, for the transfer sequence.

## 8. Part b3, as built: the transfer owns its part-off cut

**Decided:**
- `TransferOp.part_off: Option<PartOffCut>`. The cut holds the Part cut numbers (tolerance, the three heights,
  stepdown, feed, plunge feed, kerf, picks). It does not hold the bar signals or the probe ask. A new transfer
  starts with no cut.
- One seam builds the Part: `PartOffCut::part_params` gives `OpParams::Part` with the same numbers and every signal
  off. `operation::transfer_cut::cutting` gives the parameters that cut. The generation job (`collect_job`) runs the
  Part operation in place of the transfer, so the Part law and its verdicts run unchanged. The stamp is the stamp of
  that Part, mixed with the transfer's own fields. The heights, the clearance, the setup sheet rows, the retype
  carry, the posted blade corner and the model fidelity law read the Part too.
- A transfer with a cut is not "cuts nothing": an empty cache is no cache for it, as for every cutting kind.
- The cut's numbers are refused by name, with the transfer's name, by the same rules as a Part (stepdown, feeds and
  tolerance above 0, finite heights, the kerf's back stock; `is_sane` of the built Part is the backstop). The door
  runs before the shared `is_sane` door of create, paste and edit, so the message names the field. `is_sane` of a
  transfer now includes its cut, so a project file with a bad cut is refused at load like a bad Part.
- Posting: with a cut, the part-transfer record stands before the first motion record of the section (rapid or
  feed). The receiving spindle syncs and grips before the blade moves at all. Without a cut, the record keeps its b2
  place before the section end. The section turns at the sync speed with G97 (no constant surface speed): both
  spindles must turn at one speed while they hold the part together.
- File: `transfer.part_off` in the Part operation's own keys (`kept` and `back_stock` written only when not the
  default, `picks` only when not empty). Absent is no cut. No further version step (the v104 step
  covers it).
- The legacy `Part{bar_transfer: true}` is not migrated (4.2). The Part page shows its check box only when the flag
  is set, with a hover text that a Transfer operation replaces it.
- UI: the Transfer page has a "Part-off cut" check box on its Machine tab. On, it seeds the cut from the Part kind's
  seed, and it shows the Part page's own Heights, Passes and Feeds rows for the cut.

**Dropped:**
- a copy of the Part arm inside the transfer (two laws to keep the same);
- the record before the first feed move only (the blade's rapid approach would then come before the grip);
- picks on the Transfer kind: the kind still takes no picks (`PickCapability::NotTaken`), so the cut's picks stay
  empty unless a file or MCP states them.

**Not in b3:** the withdraw and sever-check records after the cut (part d), and a retype from Part to Transfer that
carries the cut (the Transfer seed stays without a cut).

## 9. Part c, as built: the carry of the kept piece

**Before c:** a stage-2 setup with stock source "previous" (or with no pick, when it holds the part turned) entered
the column carry of #317. On a lathe or a mill-turn machine, `stock_sim::carry::carry_turn` refused it by name (#321:
"a part flip or sub-spindle hand-off is not supported yet"). Every operation of the setup was refused at generation
through `rest::carry_refusal`, and the stock source command refused "previous" through `setup_stock::carry_refusal`.

**The frame, by hand:**
- Frame A is the stage-1 setup frame. Its spindle line is the world Z line through A's work offset. The blade's CL is
  the centre of its band, and the whole kerf stands on the chuck side. So the kerf flank on the kept side is the
  station of the deepest cut plus half the blade width. The kept piece is the piece cut off the free end: from that
  flank up to the far end of A's stock.
- Frame B is the stage-2 setup frame. The chuck bound to B stands face up on B's spindle line. Its face is z = 0 of
  the chuck (`sim::chuck`), and the work stands above it.
- The chuck grips the piece the grip length deep, from the top of its jaws (a jaw chuck) or its nose (a collet
  chuck, at the face). So the gripped end of the piece (A's far end) stands at `z = face + jaw top - grip_length` in
  frame B. The pick-off Z is the sub-spindle's machine Z, judged against its travel (b2). It does not place the
  piece. Why: a sub-spindle is programmed by its machine Z, and the place of the piece in the chuck is set by how
  deep the jaws grip it, not by where the axis stands.
- The turn from A to B is the one that B's part alignment states (`transform_between`). It must be a lattice turn
  that turns the part over, it must put A's spindle line on the chuck's axis, and it must put A's far end at the z
  above. Example (the test): stock z -16..28, kerf flank z -10, chuck face z 0, jaws 30 high, grip 20. The gripped
  end is at z 10, the turn is `x' = x, y' = -y, z' = 38 - z`, and the kept piece is z 10..48 (38 mm).

**Decided:**
- The carry replaces the #321 refusal only for a setup that a transfer of the setup before it names (its
  `to_setup`), only on a machine that is not a mill, and only when every check passes. The program walk, the rest
  chain and the stock source command read one decision (`carry::entry`, `Entry::Transfer`).
- The kept piece is the stage-1 field (the program of A up to and including the transfer, cut by the stock view's own
  dispatch), clipped at the kerf plane on the kept side and seen through the turn (`CarriedField`, never sampled
  again). The remnant is the same field clipped on the other side, in frame A: it stays in A's spindle.
  `transfer_carry::carried_stock` gives both.
- Generation in B reads the envelope: A's stock shell turned into B and cut at the kerf plane (an exact clamp of Z
  for a box or a round bar; the box of the kept piece for any other shell). It holds more material than the piece,
  never less. The column rest reading of the program ahead is not used in B (the raw envelope judges). The stamp of
  each operation of B digests the hand-over, so a change of the transfer, the cut, the chuck or the alignment marks
  it stale.
- A stated stock of B must hold the kept piece (its heights read it); a B with no stock of its own leaves those
  heights to their own refusal.
- Refused by name: a grip that is not a length (b2's rule, reused); no part-off ahead of the transfer; a part-off that
  keeps the piece in the main chuck; a cut whose deepest point is off the axis ("stops at diameter ..."); a grip
  longer than the kept piece; a stage 1 that may leave the piece not round, without a stated C phase; no chuck bound
  to B that turns with the part; a grip deeper than the jaws hold (jaw chuck: from the step or face up to the jaw
  height; collet: the nose); a part alignment of B that does not agree with the grip.
- A stage-1 operation is round when its cached path posts on the work spindle (`lathe_voice`: the Turn family, an
  on-centre drill), or, with no path yet, when it is of the Turn family. A probe removes nothing.
- The program walk (the column verdict) refuses by name across a transfer: the kept piece is a field, not a column
  body. A lathe program was already refused there.

**Dropped:**
- a turn computed from the transfer numbers alone (the stage-2 part would then stand where the piece is not);
- the field of the stage-1 program in the generation path (cost on each generation; the envelope is exact at the
  kerf and holds the rest);
- a sever check that samples the field (the deepest cut point is exact).

**Not in c:**
- The radial fit of the jaws to the turned diameter; the C phase angle against B's alignment.
- The stage-2 stock in the stock view and the program sim verdict; posting of the stage-2 program (part d).

## 10. Part d, as built: the hand-off words and the Z mirror

**Decided:**
- **The machine words are machine data (revision 4, 4.3).** `work_spindle.transfer` in the `.mch`
  (`crates/post/src/machine/transfer_codes.rs`): `sync_on`, `sync_off`, `phase_sync`, `phase_address`, `clamp`,
  `unclamp`, `torque_skip`, `catcher`. Each value is one control word. An unknown key, a block that is not an object,
  or a value that is not one word is refused when the file is read, with the spindle's id. The script reads
  `machine.workSpindles[i].transfer` (`syncOn` ... `catcher`, `null` when not stated). A step that is used and whose
  word the file does not state is refused by name; it is never a comment or a guess. No shipped file states codes.
  Why: builders use different codes on the same control.
- **The stream (format v1, no version step).** `PART TRANSFER <from> <to>` takes optional words after the stations:
  `SYNC <rpm> [PHASE <deg>] PICKOFF <µm> GRIP <µm> [SEAT 1]` (steps 1-4). A new line `PART RELEASE <from> <to>
  WITHDRAW <µm> [SEVER 1] [UNLOAD 1]` (steps 6-8) stands after the cut, just before `ENDSECTION`. In Rust:
  `Record::Transfer { from, to, hand: Option<HandOff> }` and `Record::Release(ReleaseRec)` (`post/cnc_transfer.rs`).
  Why no version step: v1 records took optional words before (`THREAD ... ALT 1`, `AIR 1`); a bare `PART TRANSFER 1 2`
  reads as before; and a reader older than d refuses `PART RELEASE` by name, so a stream with a hand-off never posts
  there as a comment.
- **The app** (`posting_transfer.rs`) writes the transfer's numbers on its record and the release record after the
  cut (or right after the transfer record when the transfer has no cut). Each section whose setup states a work
  spindle writes `PARAM WorkSpindle <id>` before `SECTION`. A setup that states none writes nothing, so old streams and
  every golden stay byte-identical.
- **The engine** refuses a program with a hand-off (a transfer record with numbers, or a release record), before any
  hook runs, when the script keeps the prelude's `onPartTransfer` (it carries a marker, `_camcraftDefault`) or
  defines no `onPartRelease` (`post/transfer_hook.rs`). The legacy line keeps the comment default. Only the transfer
  part of decision 4.6 is in d; channels are stage 3.
- **`fanuc-lathe.cps` writes the pick-off in order.** Before the cut: the section's `G97 S<sync> M03` (the section
  turns at the sync speed; a section that does not is refused), a note with the grip, `sync_on`, `phase_sync` with
  the angle on `phase_address` (when a phase is stated), `unclamp`, `G53 <z_axis><pick-off Z>` in machine
  coordinates, `clamp`, `torque_skip` (seat check). After the cut: `torque_skip` (sever check), `G53 <z_axis><withdraw
  Z>`, `sync_off`, then `catcher` and `unclamp` (unload). The legacy line writes the comment it always wrote.
  - `unclamp` before the approach: the receiving chuck opens before it moves over the part. The step is not in the
    4.3 list, but a closed chuck driven onto the bar is a crash, and the word is cheap.
  - The unload is the catcher word, then the unclamp: the piece drops to the catcher.
  - The seat check and the sever check use the one `torque_skip` word.
  - The phase angle takes the C sense of #2103: it is negated when the receiving spindle's C axis turns about -Z.
  - `G53` is the post's machine-coordinate move (a one-shot rapid). The receiving spindle's `z_axis` must be one
    address letter that the post does not use already (not C F G I K M N O P Q R S T U W X Z): U and W are the
    incremental X and Z of G-code system A (decision 4.1), and a longer name such as `Z2` would read as one Z word.
    Anything else is refused by name.
  - Units: the G53 values and the grip note scale with G20 (mm / 25.4); the sync speed is rpm and does not (row d
    of section 6 said "sync speed scaled": an rpm has no length unit to convert, so it stays as stated).
- **The Z mirror (4.5)** is `post/sub_spindle_z.rs`, which calls `invert::translate_rules` (extended, not copied).
  A section on a work spindle with `z_sense: post` is written in the machine's frame. The frame, by hand: the
  sub-spindle faces the main spindle, so the stage-2 frame (chuck below, free end at +Z) stands a half turn about X
  in the machine. The turning words read only the radius on the meridian and Z, so the post negates Z and keeps the
  meridian's side. The rules:
  - Z words, arc centres, `StartZ`, `OriginZ` and the thread record's Z ends negate;
  - a G18 arc (XZ, and YZ on the +Y meridian) reverses: G2 <-> G3;
  - a thread half-turn (an XY arc) reverses, as a turn about the axis does under that half turn;
  - the tool orientation number mirrors in Z: 1 <-> 2, 3 <-> 4, 5 <-> 7 (6, 8, 9 stay);
  - the spindle direction turns: `SpindleDirection reverse` is removed, or added when absent. M03 of the machine's
    frame is the other way round seen from the sub-spindle's own headstock, so the cut and the thread hand stay the
    ones the program states (a right-hand thread posts toward +Z under M04).
  The script declares `subSpindleZ = true` (the Fanuc lathe post does); any other script is refused by name. With
  `z_sense: control` the section posts as it is. A work spindle that the machine does not list is refused; a spindle
  after the first, on a Z axis of its own, that states no `z_sense` is refused (the file reader already requires it,
  so only a machine built in code can lack it; a fixed headstock is programmed in the turret's Z). The Fanuc lathe
  post notes a mirrored section and reads its thread-hand note in the program's own frame.
- **Tests:** `crates/post/tests/script_dialects/lathe_sub_spindle.rs` and `lathe_sub_mirror.rs` (expected values by
  hand), `crates/app/tests/turning/transfer_post.rs` (the stream numbers, the release place, the `WorkSpindle`
  parameter, the posted words, and the two-stage document of part c posted end to end with a mirrored stage 2).
- **One existing check changed by design:** `turning/transfer.rs` `the_posted_program_hands_the_part_over_at_the_transfer`
  expected the comment `(PART TRANSFER 2->3)` for a Transfer operation. A hand-off is never a comment now (4.6), so
  the check expects the post's refusal by name on that fixture machine (it states no transfer words, and its axis
  `Z2` is no one-letter address); `transfer_post.rs` checks the words. Test code that built or matched
  `Record::Transfer { from, to }` takes the new field (`hand: None`, or `..`); no expected value changed.

**Dropped:**
- post constants for the hand-off codes (wrong on most machines);
- negating Y as well (the full half turn): a path on the +Y meridian would move to -Y and post negative diameters;
- a mirror flag that each script reads and applies itself (each script would carry its own copy of the hand law);
- a new record in place of the extended transfer line (two records for one step);
- a feed approach for the last millimetres of the pick-off (no stated feed to use; G53 is the one-shot rapid).

**Not in d:**
- On a post-mirrored sub-spindle: canned cycles, C-axis live tooling and probing stay refused by name (the mirror's
  own refusals).
- Other lathe posts (`tormach-lathe.cps`) state no real `onPartTransfer`: a hand-off through them is refused by name.
- The pick-off outside the sub-spindle travel is the b2 door (the operation is refused when made or edited).
- The work offset of the stage-2 setup (G55) is the setup's own `work_offset`. Section 11: a transfer to a setup on
  the same work offset is refused; the test documents give stage 2 offset 2.
- The stage-2 stock in the stock view and the program sim verdict (part c "Not in c") stay open, so #4599's "Done
  means" (generates, simulates and posts) is not complete: d is `Refs #4599`.
- Channels, barriers and the multi-stream post (stage 3).

## 11. Second review of #4600: the posted hand-off, made safe

The review printed the posted two-stage program and found four outputs that crash a machine and
that the post did not refuse. Each is closed by one rule for its class.

- **The blade leaves the cut in X only while the receiving spindle grips.** The part-transfer
  record stands after the blade's approach, before the cut's first feed move, and the release
  (sever check, withdraw) right after the cut's last feed move, so the Part law's retract runs once
  the part has left (`posting_transfer.rs`). Between the two, a move past the cut's own Z extent
  toward the receiving spindle (+Z of stage 1), where its chuck stands, is refused by name. Before,
  the release stood after the retract: the blade rapided from Z-13 to Z18.5 through the jaws.
  The stage-1 collision check still does not see the receiving chuck; the rule keeps the blade out
  of its side instead.
- **A work spindle that is not the first turns in its own words.** `work_spindle.spindle_words`
  (`forward`, `reverse`, `stop`; `crates/post/src/machine/spindle_codes.rs`) is machine data, as
  the hand-off words are. `fanuc-lathe.cps` writes them for a section on any work spindle after the
  machine's first, under either `z_sense`, and refuses by name a word it needs that the file does
  not state. Before, the sub-spindle section posted the plain `M04`, which on a twin-spindle control
  turns the selected spindle, normally the main one with the bar remnant, while the part stood
  still. The mirror's direction turn (4.5) is kept, read in the stated words' senses: `forward` is
  M03's sense and `reverse` M04's, each seen from the spindle's own headstock. A control that
  selects a spindle with its own word (a select code before plain M03) is not covered: its file
  cannot state that yet, and such a section is refused for want of its words.
- **Stage 2 has its own part zero.** A transfer whose `to_setup` posts at the work offset of the
  setup it hands from is refused at the door and in the program gate (`operation/transfer.rs`).
  Before, both setups posted G54, and the mirrored stage-2 moves ran from the main spindle's part
  zero toward the main chuck.
- **The hand-off order.** A transfer with no part-off cut of its own after a Part operation of the
  same setup is refused at the door and in the gate: the Part frees the piece before the grip, so
  the receiving spindle would close on nothing. The carry no longer reads a Part ahead as the
  transfer's cut. A transfer with no cut hands over a part the giving chuck still holds: its release
  carries `OPEN 1` (`ReleaseRec::open_from`, property `OpenFrom`), and the post writes the giving
  spindle's own `transfer.unclamp` after the clamp and before the withdraw, or refuses by name when
  the file states none.

The tests that pinned the old order, the review's example programs or the plain spindle words were
changed by design, and each says so; every other expected value is unchanged.

**Known limit (from the review's notes).** The carry places the gripped end at `stock.max.z`, the
stock box. When stage 1 faces the far end, the real piece is shorter than the box, and the grip in
the model is deeper than the grip on the machine. `pickoff_z` does not place the piece, so nothing
ties the model to the machine yet.

## 12. The review-fix completion: the retype door names the kept override first

**Chosen:** in `ChangeOperationKind`, the `kept_override_gate` call stands just before
`transfer::door`, not after the area and do-not-touch checks. The retype pin
(`an_edit_to_a_transfer_refuses_a_kept_spindle_speed`) drives `ChangeOperationKind` with
`OpType::Transfer.ordinal()`.

**Why:** the review-fix commit added the Transfer arm to `kept_override_gate`, but on the retype
door the arm was unreachable: `transfer::door` runs first, and the retype seed states no
`to_setup`, so every retype to a Transfer was refused by the transfer door's message before the
override law could speak. With the call moved, the message that names the number the user must
clear fires first, and the transfer's own doors follow. The edit command's retype guard refuses
any kind change, so `EditOperationParams` never reaches the law: the retype menu's command is the
one door.

**Dropped:** weakening the pin to the transfer door's `to_setup` message - it would not pin the
override law at all; and moving the call before `family_gate` - a larger reorder than the law
needs.

