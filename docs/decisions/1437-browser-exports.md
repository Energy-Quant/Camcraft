## #1437 - Browser build: setup sheet, tool list, stock STL and tool library export as downloads

**Decided:** in the browser build, the four exports that #1437 names hand
the bytes the desktop writes to a download (`browser_files::offer`), with
one builder shared by both paths:

| Export | Download name | Type |
|---|---|---|
| Setup sheets | `setup-sheets.txt` | `text/plain` |
| Tool list | `<setup>-tools.csv` | `text/csv` |
| Machined stock | `machined-stock.stl` | `application/octet-stream` |
| Tool library | `tools.camtools` | `application/json` (the `camtools` format is a JSON document) |

The browser offers one format per export: the tool list as CSV (the
desktop's default name), the tool library as CamCraft's own `.camtools`.
The desktop's save picker still chooses text, PathPilot or Hurco by
extension; a page has no picker to choose with, and the defaults lose
nothing.

**Why:** the #1431 split (bytes from one function, the desktop writes,
the browser downloads) keeps the two outputs byte-identical, and a pin per
export compares them.

**Not done (scope):** "`NO_EXPORT` has no remaining users" held only for
the issue's four exports when it was filed (commit c1f127b3c). Four
exports added later still grey with `NO_EXPORT`: Agie inspection
(`ExportAgieInspection`), tool profile DXF, fixture profile DXF and holder
files. They are outside #1437's list. Recommended: one follow-up issue
that gives them the same split. `NO_EXPORT` no longer names an issue
number; its doc comment lists its users.

**Considered and dropped:** converting all eight exports here (double the
issue's scope); a name prompt per export (`ask_name`, as Save As does),
since each export already has a fixed default name.

**Cost to change later:** small; a different name or type is one string
per export.
