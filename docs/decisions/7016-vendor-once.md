## #7016 - the machine vendor shows once

- **What was decided**: One helper, `Machine::display_name()` in `crates/post/src/machine/rows.rs`, makes the display name. A model that starts with the vendor as a whole word (any case) is the name. Otherwise the name is vendor, space, model. The Machine Properties row, `Machine::summary()` and the Debug info report use it.
- **Why**: The built-in Picomax 55 has the vendor in both fields of its file. The file data and the machine id stay as they are.
- **What was considered and dropped**: Editing the machine file (dropped: the issue says to keep the contents). A plain substring test (dropped: "Acmetron" would hide the vendor "Acme"). The other sites (editor title, library name, MCP text, tree) show the model alone, so they show the vendor once already.
- **Cost to change later**: One function and three call sites.
