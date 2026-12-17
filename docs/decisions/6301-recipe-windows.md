## #6301 - cut recipe windows keep the kit order (slice 2)

**Decided.**
- The Save and Apply windows of the cut recipes keep their buttons in the kit footer (`kit_window::dialog`). Save: Save, Cancel. Apply: Apply to Stock, Apply to Current Pick (the left action), Cancel. No window draws its own footer buttons now.
- The Replace question is a kit prompt over the Save window, with the confirm "Replace <name>". Before, it replaced the window body and the confirm was a bare "Replace".
- Rename and Delete of a saved recipe are in the Apply window. Delete asks through a kit prompt with the confirm "Delete <name>". Rename swaps the list for a "New name" field and the footer for Rename and Cancel. A name that another recipe has is refused by name (the library call `cut_recipe::rename`), and nothing is written.
- Enter answers no question. Escape and Cancel close only the question. Only a click on the named button writes the library file.
- `Prompt::CutRecipe` in `kit_prompt` is a new variant that is never "active" in the state: the draft of these windows is window data. It takes keys while no other listed prompt is open.

**Why.** The UI owner rule on #6176 and the Done means of #6301: one place sets the order and the keys, and a destructive answer names its target.

**Dropped.**
- A disabled "Apply to Current Pick": the kit footer can only disable the confirm. The button now does nothing without a pick, and the window shows the hint text.
- Rename in a prompt: a prompt holds only a message. The Apply window shows the field instead.

**Cost to change.** Low. The two questions are in `cut_recipe_prompts.rs`; the footer is one call in `cut_recipe_dialog.rs`.
