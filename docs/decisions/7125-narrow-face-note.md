## #7125 - a pocket piece narrower than the tool is named, and the other pieces still cut

**Decided:** When a 2D Pocket region has more than one piece and the tool has a centre in at least one of them, each other piece with no centre is left out and named in a note: `a pocket piece at (x, y) is narrower than the tool and was left out`. The place is the centre of that piece's box, in millimetres, to three decimals. A region whose every piece has no centre stays refused with `pocket is narrower than the tool`. A piece of at most 0.01 mm² stays the sliver door and is not named. The same note is attached when 2D Adaptive Spiral runs with a Do not touch item that reaches the region (`adaptive_spiral_avoid_on`). It is also attached when a 2D Pocket runs with a Do not touch item that reaches the region (`pocket_avoid_seated_on`, pinned through `pocket_avoid`). The note is a plain note: the path status stays `ok`. It does not join the lost-coverage list that makes a path incomplete (PR #7207) until that list is on main.

**Why:** Several picked floors become one region. The generator already drops a piece that erodes to nothing and cuts the rest, with no note. The same piece alone is refused. A user who sees `ok` thinks every floor was cut. The issue allows a note or a refusal of the whole operation. The note keeps the cut of the pieces that fit.

**Dropped:** A refusal of the whole operation when one piece does not fit. That stops the pieces that do fit. An edit-time warning in `pocket_fit_advice`. That door warns only when the whole region has no centre, and Generate is the step the issue runs.

**Not exercised:** Rest machining (`emit_rest_avoid`) and Trochoidal Adaptive (`adaptive_trochoidal_avoid`) do not call this note. A narrow piece on those methods is still left out with no such note.

**Change later:** The note could name a picked face id when the app still has that id. The motion generator sees only the region. Rest machining and Trochoidal Adaptive could attach the same note. After PR #7207 merges, this note could join the lost-coverage list that makes a path incomplete.
