## #5798 - the turned stock's own top under a compound tilt

- **Chose:** in a tilted plane's verify, the stock top (`stock_top_z`) is
  the highest vertex of the stock's own facets in the frame, where the
  stock mesh is known (`model_fidelity::stock_fidelity_known`): the setup's
  or the carried stock, else the source itself when it is the stock. A
  linear height takes its max over a mesh at a vertex, so this is the exact
  top of that mesh. The live first-traverse recheck reads the same top.
- **Why:** the old top was the highest corner of the stock's world
  axis-aligned box seen in the frame. For a box turned onto a compound
  frame (a 30 / b 20), that box stands far above the stock's own top face,
  and the rapid check convicted rapids 2 mm over the stock (local Z 12 over
  10). The post was blocked for every such pocket.
- **Safety:** where the stock mesh is not known, the world box stays (an
  over-report, never a hide). A model source still reads its part box
  beside the stock top. The rapid law itself is not changed, and the
  `kerf_tilted_stock` pin of a rapid through the turned stock still runs.
- **Placement:** the helpers moved out of `first_traverse.rs` into
  `operation/tilted_top.rs` (400-line rule); they stay in `app`, beside the
  callers that read the setup's stock from the world.
- **Dropped:** judging each rapid against the turned mesh in the rapid law
  (a `sim` change with a new oriented-stock input): larger, and the top
  fixes the reported case; and the vertex top for a model part (its chord
  error is not known here).
- **Cost to change later:** low. Both callers pass the stock through
  `tilted_top::exact_stock`; returning `None` there restores the old box.
