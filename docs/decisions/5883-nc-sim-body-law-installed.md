## #5883 - The NC target-model body law judges the installed body and neck

**Decided.** `nc_sim::checks::verify_sections` builds the cutter of the
solid law against the target model from `NcTool::installed` (#5854): the
judged tool's tip, `Cutter::with_body` over `installed.stack(&tool)` (the
body's holder bands and the drawn neck), then `Cutter::judged` as before.
This is the cutter the CAM keep law reads (`operation::generate`,
`Cutter::of(&tool).with_body(&geom, &holder)`). A tool with no body and no
neck reads the plain holder and shank cylinders, as before. The solid law
and the fixture laws now read the same installed stack. The rapid-in-stock
check (#5770) reads the same cutter: `checks::judged_cutter` is the one
source for both. Its verdict does not move: that law reads only the radius
and the tip, which the installed and the stored tool share.

**Why.** A collar wider than the holder cylinder struck the part with no
NC finding (a silent pass), and a drawn neck that clears was refused by the
stated shank. CAM found both correctly.

**Stacked on #5881.** `NcTool::installed` comes from open PR #5881 (#5854).
The branch merges that PR's head (fd356d753), unchanged, on top of main.
The worker took this unattended: copying `Installed` would give two
writers of one type and a sure conflict. The PR merges after #5881. Its
own diff is then this issue's change only.

**Dropped.** (1) `Cutter::of(&s.tool.tool)` with the body only: the judged
tool's tip and the drawn neck would still be lost. (2) A switch in
`NcSimOptions`: the installed assembly is the truth, not a mode.

**Stamp.** The NC simulation is a pure read of the document: no stored
verdict, no cache key. No stamp salt moves.

**Change later.** Go back to `Cutter::of(&s.tool.tool)`. A collar strike
against the part then passes the NC body law again (unsafe).
