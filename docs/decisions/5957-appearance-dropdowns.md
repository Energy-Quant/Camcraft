## #5957 - Appearance dropdowns on the kit dropdown

**Decided.** The Colour theme, Colour vision and UI scale pickers of the
Settings window draw as kit dropdowns (`layout::kit_menu`, `layout::kit_choice`).
They were egui combo boxes. The choices, their order and their effects are the
same. The theme list keeps its disabled rows and their reasons in the browser build.

**Why.** Owner decision of 6 Dec 2026: conform to SolidCraft in all cases. The kit
dropdown also tells the settings search the word it shows, so a search for
"dark" finds the Colour theme row.

**Not done, and why.** The kit page `prefs_appearance_page` is not used. It needs
the three kit gaps on #6159 (stepped UI scale, host theme files, English text)
to be decided first. The page stays our own until then.

**Cost to change.** Low: one function, `appearance` in `settings_window.rs`.
