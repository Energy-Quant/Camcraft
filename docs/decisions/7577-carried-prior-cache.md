## #7577 - a crossing prior is read from the world's store

**Decided.** The prior of an operation whose program ahead crosses a
carried setup boundary (`rest::prior_plan` with `crosses`) carries a key:
#321's carried-body key with `through_consumer` (origin stock, lattice
radius, engine, every turn, every cutting atom's moves and tool atom), plus
each cutting atom's drill and nose flags, under the tag
`camcraft-carried-prior-v1`. The key is staged with the world; the grid
lives in the world's own #6555 store (`stock_state::store`, `Kind::Left`,
its byte budget, freed with the document). `PriorPlan::simulate` serves a
hit and sweeps only on a miss, on whichever thread reads it.

**Why.** The crossing prior bypassed both caches (the same-setup prefix
store and the #321 entered-body cache), so every generation of every
operation in a turned carried setup swept the origin setup's cuts through
every turn again: 43-80 s per 2D Contour, unchanged, on a 4-setup lab job,
against 0.0 s on its own stock.

**Considered and dropped.**
- Computing the grid at staging through `carried_cache::body`: reuses the
  thread-local cache, but moves a sweep onto the MCP session thread on a
  miss (#3035) and simulates for a clean job that never reads its prior.
- A process-wide cache: shared across documents and test threads, cleared
  by any `new_world`, so a pin on it is racy; the world's store is not.
- Starting the prior from the cached entered body and sweeping only the
  consumer's own operations: the cached body has had its history read
  (`into_body`), so continuing from it is not proven equal to continuing
  the raw carried stock.

**Cost to change later.** Local: the key function, one store helper
(`stock_state::Keyed`) and the plan's field. A change to what the sweep
reads must move the key (bump its tag), as for #321.
