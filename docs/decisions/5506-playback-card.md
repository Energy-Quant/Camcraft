## #5506 - The Simulate playback card at the bottom of the view

Agent: issue worker, unattended.

**What was decided**

- The transport is a card at the bottom of the view's room
  (`egui_app/playback_card.rs`), inset like the pills, as wide as the
  view. The view's image shrinks by the card's height, so the Display
  pill, the view's control bar and the Issues pill sit over the card
  without a change of their own (they lay out from the view's rect). The
  card is drawn by the viewport, not as a panel-host card: the host's
  bottom row is full width (decision of #5503) and would put the card
  under the side cards, not between them as revD-7 draws it. The Issues
  card and its tabs (#5700) stay untouched, so the two PRs merge in
  either order.
- The card shows while the simulation is armed, the same condition as
  the old bar. The ribbon's Simulate cell arms it on each tab. A
  Simulate tab with no simulation armed shows no card, so a frame with
  no simulation computes no timeline (#2238 frame-cost rule).
- Controls, from left to right: Previous op, Play or Pause (the accent
  disc), Next op; the place line over the timeline; the time; the speed
  box; Stop. Stop is kept (revD-7 draws no Stop): the card is the one
  place that leaves the simulation besides the ribbon cell, and the
  tests and users had it. The buttons keep their words as AccessKit
  names ("Play", "Previous op", ...). The marks are painted shapes, not
  icon files, so no asset is added.
- The timeline has one segment for each operation run
  (`OpStarts::of`), as wide as its share of the program time, with the
  operation's name under it. A press or a drag on the bar goes to the
  time under the pointer and keeps the play state (as the old slider
  did). A click on a name goes to that operation's start and pauses, as
  an op step does. The bar is the AccessKit slider "Simulation time";
  each name is a button with the description "Go to the start of <op>".
- The place line is the old readout without its seconds
  (`shell::sim_place`): operation, then the segment's verb (RAPID, the
  feed with its unit, DWELL, END, STANDBY), then the head letters when the
  head is off home. The time is a clock, `mm:ss / mm:ss` (`h:mm:ss` from
  one hour). The speed box says `4×`.
- revD-7's "pass 2 of 6" is not shown. The timeline (`sim::Seg`) has no
  pass index, and adding one is a change of the simulation, which this
  issue excludes. A later issue can add a pass index to `Seg` and the
  card shows it in the place line.
- The lines about the run (the hidden-stock note, the early stop, the
  calculation before playback with Cancel) and the Deviate verdict bar
  (rest and gouge, Frame gouge) keep their strips at the top of the view.
  The card never covers them (Prime Directive). The card is cut from the
  room below those strips, never from the window. In a window too short for
  the card and a usable view (the view keeps at least two control heights),
  the card is not drawn and the view takes the room: the strips are never
  the part that gives way. Stop is then not on screen; the ribbon's
  Simulate cell leaves the simulation, and a taller window brings the card
  back. Tests pin the note, the Deviate bar and the card's place at 768,
  320 and 260 points high, and the split at every room height.
- The Issues card folds to its pill when the Simulate tab opens
  (the pill and its fold are `5503-issues-card.md`), on the switch only: a
  click on the pill opens it again on the Simulate tab. The pill keeps the counts.
- In a narrow card the parts leave in an order (`playback_card::parts_for`):
  the speed box first, then the operation names, then the timeline, which
  the place line replaces with "too narrow for the timeline" (a bar with
  no width would seek to the start on a click). The clock goes last, only
  when Stop and the clock would run into the step buttons. The tiers are
  pinned at widths from 1000 down to 200 points.
- The fold uses `Workspace::fold`, not `close`: the card keeps its place and
  size for the pill, and the switch cannot raise a refusal.
- The done part of the timeline uses the accent token and the Play disc
  the accent fill with `on_accent` ink. The theme has no green token;
  revD-7's green is not added here.

**Why**

- The issue asks that only the controls move: the playhead (`Sim`), its
  clock, the op steps and the stock removal are the ones the old bar
  drove. A card in the viewport reuses them all and changes no machine
  output and no simulation result.

**Considered and dropped**

- A panel-host card (`Tab::Playback`): full width under the side cards,
  a new tab variant across the workspace, and a conflict with #5700's
  work on the bottom card.
- A card over the view's image: it would cover the Display pill and the
  hint line, and the viewport's pointer law would need a hole for it.
- Showing the card on the Simulate tab without an armed simulation: it
  computes the timeline on frames with no simulation.

**Cost to change later**

- Small. The card's layout is `playback_card::split`; the timeline is
  `playback_card::timeline`. A pass index or a green token is one field
  each.
