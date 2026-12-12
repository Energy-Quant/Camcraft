## #2108 - rest Adaptive: a sharp corner and a narrow neck stay refused, and the refusal says what to do

**What was decided.** Both shapes keep their refusal (option (a) for the
sharp corner, "keep the refusal" for the narrow neck). The refusal text of a
run that cannot hold the optimal load now names the two shapes that cause it
("a corner too sharp or a gap too narrow for this tool") and the remedies
("use a larger corner radius, or choose Waterline or Offset rings"). The
text names only remedies that a run proves: the square pocket with 3 mm
fillets plans and holds every law. The place (X, Y, Z) stays in the error,
and both load values print with one decimal. The two pinning tests in
`crates/motion/tests/rest_adaptive/main.rs` now pin the shape words and the
remedies, and that the text does not name a smaller tool. Taken unattended (Autonomous always) on the maintainer session's
order to work the issue.

**Why.** The Prime Directive: the output is correct, or it is visibly
refused. A refusal with its place and a remedy is safe and the user can act
on it. The two other options change what the tool does to the stock:

- (b) Leave the corner rest standing with a note. Over the 2% coverage
  bound this hides more stock than the next finishing pass expects; that
  pass can then take a load that nobody planned. Under the bound, (b) is
  already the behaviour (`held_back` note), and it stays.
- (c) Cut the corner over the load up to a named cap. This breaks the
  measured load law of the planner (each pass at most the optimal load plus
  the 5% margin) and needs a new cap parameter with its own validation.
- A trochoidal plan for a narrow neck is a new algorithm with its own step
  law, entry and load proof (start from Otkur and Lazoglu 2007, Stori and
  Wright 2000). It is too large for this issue. A smaller tool is not
  proved to cut the neck either: with a 12 mm previous tool and
  `rest_params()`, the review probes of PR #6073 found the 60 x 40 square
  pocket and the `bays(6.0)` neck still refused with 2 mm and 1 mm tools.
  The refusal stays because it is safe: no stock is cut over the load and
  none is hidden. The remedies that remain are a larger corner radius (for
  a corner) and Waterline or Offset rings.

The planner cannot yet tell a corner from a neck at the refusal site: both
reach the same `Fail::Load` (`adaptive/rest/pass.rs`). Thus the text names
the two causes, not one.

**Considered and dropped.** (b) and (c) for corners and the trochoidal neck
plan, for the reasons above. A shape tag on `Fail::Load` (corner or neck),
dropped: it needs new geometry at the refusal site (the width of the center
area at the point), and the text with both causes names the remedies that
remain for either cause. The remedy "use a smaller tool", dropped from
the text: no run proves it (2 mm and 1 mm tools stay refused on both pinned
shapes).

**Cost to change later.** Small for the text (one `format!` and two test
assertions). To build (b) over the bound, (c) or the trochoidal neck: a new
issue, a new pass kind in `adaptive/rest/`, and the load, gouge and coverage
proofs that the existing passes have.
