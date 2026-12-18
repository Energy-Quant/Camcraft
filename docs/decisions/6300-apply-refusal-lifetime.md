## #6300 - Operation draft refusal lifetime

Derive the Issues row from the operation pane's current draft and the document revision it mirrors. Match duplicate reasons within the same operation. This keeps the reason tied to the correct editor when the document changes and lets a second operation report the same reason.

A stored row would need explicit cleanup on draft edits, editor changes, undo, redo, and project replacement. The existing draft lifecycle already covers those transitions. Changing the lifetime later would require updating the row predicate and the transition tests. It would require no project migration.
