## #6545 - Keep the bore credit and name program gouges across setups

### Name the operations

**Decided.** The naming change kept the recorded cell count, depth,
position, and tolerance. For a program that spans setups, keep the
selected cell's frame and cut height for attribution. Use the same
setup transform that carries stock. Run each operation on one column in
its own frame with the existing cutter simulation. Show up to five
operation labels with their setups, in program order. Say when no match
can be identified. The live Issues row opens the operation only for a
single match and uses the existing Checks action otherwise.

**Why.** Cached moves belong to their operation's setup, regardless of
which setup is open. A reported cell can be on the carried underside or
on a stock block that the program set aside. The displayed overcut
position predates this change. The naming code uses the cell's physical
cut height and only the operations on its stock block. The test
`a_flip_names_the_gouge_on_the_carried_underside` covers the underside.

**Dropped.** Matching in the active setup's frame can point to the wrong
operation. The one-setup naming approximation can combine a move's
deepest point with a different point on the move and can overstate a
shaped cutter's reach. The one-column test reuses the simulator's tool
profiles and move handling for multi-setup attribution.

**Cost to change.** The attribution data is transient. A later change
can revise the name format or navigation without migrating saved
projects.

The three quarter-turn pins compare each refusal against the exact
baseline text before its new suffix. The clean program posts.

The names and navigation target are derived when the verification result
is read. Undo and redo invalidate the Issues cache. Opening a document
rebuilds the result from the saved operations, and a legacy operation
without a setup still resolves through the first-setup rule. Suppressing
the implicated operation can remove the row, and undo restores it.

### Apply the through-bore credit in the frame that judges the cut

**Decided.** Keep the #7091 geometry rule. For one setup, apply it on
the final verdict's display lattice as on main. Before a side-on turn
or a new stock block, apply it in the frame of the departing stock.
For a flip, apply it on each face before combining the verdicts.
Collect the credit notes for verification and posting. The incoming
stock comparison still reads the credited final verdict. Operations
that use incoming stock still receive the physical cut body.

**Why.** A modeled through-bore wall consists of chords. The narrow
band between the chords and the fitted circle is the same air
regardless of the cutter that reaches it. The recognized through bore,
trusted radius, sagitta limit, and candidate cell must satisfy the
same checks as on main. Reamer, boring bar, circular mill, and binary
STL pins check the one-setup and side-on results and notes. Separate
pins cover a new block and a carried underside.

Measure each departing verdict's reach on its own lattice and facets
before combining it with the final verdict. The oversize, offset,
blind-floor, adjacent-gouge, absent-bore, and coarse-chord pins compare
the refusal across one and two setups.

**Dropped.** Matching a drill's kind, radius, axis, and cut height added
a second eligibility rule. It refused valid through cuts, including
an STL bore whose fitted radius differs slightly from the nominal
drill. Removing this rule also removes the candidate-column replay
and analytic-axis lookup from bore credit. The separate cutter test
for naming a gouge still runs for a refusal across setups.

**Cost to change.** The credit and its receipts are recomputed from
the model and the stock at the point of judgment. There is no saved
state to migrate.
