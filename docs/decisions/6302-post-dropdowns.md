## #6302 - Post option dropdowns on the kit (slice G2)

**Decided:** the five post option dropdowns of the Post page (threading, end units, between setups, WCS rotation, output) use the kit dropdown through `kit_choice`. Rows, order, values, commands, hover texts and accessible names stay the same.

**Why:** group G of the audit (#6292) lists the raw `ComboBox` as a surface that the kit already covers.

**Dropped:** the registry post picker of the same page (it mixes names and files, so it needs `kit_menu` and its own pins). The four dropdowns of the Post dialog tabs stay raw: another open PR changes that file.

**Cost to change later:** low. Each dropdown is one `kit_choice` call over a row list.
