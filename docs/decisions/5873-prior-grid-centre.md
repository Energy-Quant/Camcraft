## #5873 - The prior-grid rapid check pads by one cell diagonal

**Decided:** `prior_clear` pads the rapid capsule by one cell diagonal (`r + cell * sqrt(2)`). The stock model stays as it is. `cut_chord` still lowers a column when the disc covers the cell centre.

**Why:** A face edge that sits just past a cell centre marks that column cut, while stock still stands toward the next centre. On a row midway between centres, and at a 90-degree outside corner, that standing stock is more than one cell from the nearest uncut centre (up to one cell diagonal). A pad of one cell acquits a rim that has entered it. One cell diagonal reaches both. The same pad still covers a capsule that meets no cell centre (#2121).

**Considered and dropped:** A pad of one full cell only. It reaches the next centre on the same row, and misses the midway row and the outside corner. Lowering only fully covered cells on a verify read was also dropped: the grid stores a height, not a coverage bit, so that read is not a predicate on the stored height. Changing `cut_chord` would change the stock model, not only the verify read.

**Not fixed:** A ridge whose two neighbouring centres were both lowered is still invisible. A cell-diagonal pad does not see it. Issue #5873 names that ridge (about 0.36 mm at a 0.375 mm cell). That remainder is #6224. A later change needs a coverage record, or a different stock read.

**Cost to change later:** A smaller pad, or a coverage bit, changes this one function and its pinning tests. Callers of `acquit_traverses_by_prior` stay the same.
