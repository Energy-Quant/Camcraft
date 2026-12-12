## #4215 - D1: chain picks follow in the face follow's step (Q6)

**Decided.** A chain pick on a `.sc` model follows in the same pass over the pick stores as the face and patch picks of #4213. It uses the same undo step, the same `needs_review` line and the same re-import report. The pick's kind in the report is `edge`, and its names are one `a | b` pair for each pair of faces that its edges join, for example `edge 'F2:bottom | F2:side:a' of 'part' followed by its SolidCraft name after the model was imported again`.

- The hook is the `Chain` arm in `Follow::plan` (`commands/update_model_follow.rs`). The app half is `commands/update_model_follow/chains.rs`. The match is `camcraft_geometry::source_chains`.
- `Follow::snapshot` now also keeps an operation that holds only chain picks on the model.
- A Probe or a Slot keeps the numbers that its pick set. Its chain pick does not follow, as for its face pick (D5 of #4213), and the report names it.

**This is the maintainer's call (Q6).** The other form is a separate step for chains.

**Why.** One step keeps one undo, one review line for each operation and one report. The rules of #4213 (visible, never assumed, refused at generate when it cannot follow) apply to chains unchanged.

**Considered and dropped.** A separate chain step after the face step. It costs a second undo entry and a second review line for the same re-import.

**Cost to change later.** The chain arm is one match arm. The chain revisions are built only when a chain pick needs them.

## #4215 - D2: the names of a chain are a set of face pairs (Q7)

**Decided.** For each edge of a chain, the follow takes the two facets on the sides of the edge (`TopEdge.facets`) and the record face of each (`SourceFaces::face_of`). The signature of the chain is its closed flag and the set of the unordered pairs of SolidCraft names. A chain follows when exactly one new chain of the same unit has an equal signature.

- Every edge must lie between exactly two facets of two different record faces. A sheet rim, a fold of three facets, or a crease inside one record face gives no signature, and the pick does not follow.
- A record face's `former` name counts as its name, as in #4213.
- No two of the faces that the old chain joins may have one name, because then the names do not say which faces it joined. A new chain like that is never a candidate.
- The old chain must be the only pickable chain of its unit with its signature. The new chain must not be in the old revision (in any unit), its names must be verified, and it must answer to the names of no other old chain.

**This is the maintainer's call (Q7).** The other form is the ordered list of pairs, with equal neighbours merged, compared free of direction and start point.

**Why.** SolidCraft names an edge by the two faces it joins. A set does not depend on walk direction, start point, chord count or how a straight edge is cut into pieces. The checks for one old chain and one new chain cover the ties.

**Considered and dropped.** The ordered list. It also tells apart a chain that meets the same pair twice (`A|B, A|C, A|B` against `A|B, A|C`), but it costs a cyclic compare, and no case of that shape is known.

**Cost to change later.** The signature is `ChainRevision::pairs_of` and `answers` in `source_chains.rs`.

## #4215 - D3: a pick keeps its unit (Q8)

**Decided.** A chain pick stores a tangent chain, a run or one lone edge (the Alt pick). The follow finds the unit of the old pick in the order of `feature::resolve_chain`, and it searches only the new chains of that unit. If only a chain of another unit has the names (an edge that was joined to its neighbours, or split from them), the pick does not follow, and the report says why.

**This is the maintainer's call (Q8).** The other form lets a lost tangent-chain pick fall back to the run with the same names.

**Why.** A fallback to another unit changes what the pick means. The user picked one whole chain, and a run is only part of the new chain.

**Considered and dropped.** A fallback from a chain to a run. It is possible later as one more step in `follow`.

**Cost to change later.** One arm in `source_chains::follow`.

## #4215 - D4: what is in and what is left out

**Decided.** Open chains, closed chains and chains beside curved faces are in. The follow leaves out only what the names cannot tell apart:

- an edge that lies inside one SolidCraft face (a crease of a coarse curved face);
- one chord of a round, picked alone: it has the same names as the other chords, so the old signature is not unique;
- vertex picks;
- the stores that #4213 does not walk: setup WCS and axis picks, fixture-locate picks and electrodes.

**Why.** On the 60 mm to 80 mm bracket of the #3915 baseline, all 10 lost chains are open, and 3 lie beside the curved patch. A rule without them carries none of the 10.

**Considered and dropped.** One-pair chains only. That carries 9 of 10 on the baseline, but not a rounded outline picked as one chain, which is the usual router profile.

## #4215 - D5: the follow reads its own features and its own pickable edges

**Decided.** The chain follow uses the two `Features` that the face follow already builds with `feature::features_of_facets`, never from the digest caches. The cached features can carry the facet order of another mesh, and then a facet index names the wrong record face. The test for "a click can land on this edge" runs on the same features: `pick::feature_graph::feature_edges_of`, the edge filter of the pick graph, now a public function. The lone-edge unit is listed with one lattice for the whole model (`feature::lone_edge_runs`), because `run_of_edges` builds a lattice on each call.

**Why.** The facet indexes in `TopEdge.facets` are valid only for the facet array that built the features. The pick graph's own test keeps "pickable" the same at pick time and at re-import.

**Cost to change later.** None in the file format: nothing new is saved.
