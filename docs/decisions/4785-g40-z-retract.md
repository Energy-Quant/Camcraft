# Decision: `G40` on a Z-only retract block (#4785)

- **Cancel-mode start on `G40` without XY:** Public FANUC-type operator manuals (and RS-274/NGC §3.5.16) define `G40` on a block with no XY motion as starting cancel mode: the Z-only move executes at the last offset XY point, and the next XY `G0`/`G1` line performs the cancel move to its programmed XY point (an arc as that first XY move is refused by line).
- **Program end (`M2`/`M30`/EOF) after `G40` on a Z-only retract:** When `G40 G0 Z25.` is followed directly by `M30` (or `M2`/EOF) with no subsequent XY move, compensation is already in cancel mode and the tool has retracted in Z at the last offset XY point, so the held span is laid down through the Z retract and compensation turns off (`Mode::Off`) instead of refusing `M30`.
- **Stops and tool changes before the cancel move:** `M0`/`M1`, `M6`, `G28`, `G30`, and `G53` before the cancel move remain refused by line, as before.
