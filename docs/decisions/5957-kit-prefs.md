## #5957 - The Settings window on the kit Preferences window (part 1: frame, pages, search)

**Decided.** The Settings window is SolidCraft's kit Preferences window
(`solidcraft_ui_kit::prefs_window`) as it is: its title bar, page list,
search over every page, Restore page defaults, and OK / Cancel / Apply
over a snapshot. CamCraft's own window frame and page list
(`window_chrome::window` + `selectable_label` list) and the per-section
"Reset to defaults" buttons are deleted. The pages keep CamCraft's rows
inside the kit window. Owner decision of 6 Dec 2026: "Conform to
SolidCraft in all cases"; the Settings window uses the kit window as is,
with OK / Cancel / Apply.

**Supersedes #3025.** The apply-at-once design of #3025 (each choice kept
in the per-user file at once) is replaced: a choice still shows at once,
but `prefs.json` and `view.json` are held while the window is open
(`State::prefs_hold`, `state_settings.rs`). Apply writes them and keeps the
window open; OK writes them and closes it; Cancel, Esc, the title bar's
close and the app bar's gear put every setting of every page back from
the snapshot taken when the window opened (or at the last Apply). A file
is written on Cancel only when a value in it changed while the window was
open (it then gets the old values back); Cancel of an unchanged window
writes no file. A cadmpeg path typed while the window is open waits for
Apply too: an import reads the file, so an import started meanwhile uses
the path kept before (the status line says the new one counts from Apply
on). The path being typed is the window's draft in `State`: it is kept
when the field is left, when the page changes, and on OK or Apply, and
it goes with the window on Cancel or any other close.

**Changes from outside the window.** The window is not modal: a shortcut
(Ctrl+Plus), a menu or a command can change a setting while it is open.
Cancel takes back only what the window changed: before each frame of the
window, a setting that changed since its last frame moves the value
Cancel puts back (`PrefsHold::base`). Its file write waits with the rest
and is made on the close. The window's own theme and colour-vision picks
run at once (not queued), so they never look like a change from outside.
Cancel puts the theme and the colour vision back as one pair
(`State::restore_theme_pair`): the colour-vision gate runs one time, on
the pair, against the tokens of the theme to put back. One pick after the
other, each pick's gate would see a half-restored pair and refuse a pair
that was valid at open. Only a pair that no longer passes (a theme file
went away or changed) goes back one setting at a time, with each refusal
named.

**Failures.** Apply and OK write the held files first (the kit's
`confirm`): a file that cannot be written is named in the Issues card,
the window stays open and editable, and the change stays held for the
next Apply or OK. Cancel after a partly failed Apply (the cadmpeg path
written by this window, the view file refused) writes the old cadmpeg
path back into the file; a path another writer put in the file while the
window was open stays (`PrefsHold::wrote_cadmpeg`). A theme file that went away while the window was open
cannot come back on Cancel: that is named in the Issues card, the theme
in force stays, every other setting goes back, and the window closes
(the kit would keep a window whose restore fails open, and a missing
file would never let it close). Restore page defaults sets the theme at
once, so a Cancel in the same frame puts it back.

**Keys.** While the cadmpeg field has the focus it holds the keys
(`Host::keys_captured`): typing goes to the field, not the search, and
Esc leaves the field, not the window. When the field is not drawn in a
frame (another page is shown) it lets the keys go and its draft is kept.

**Quit with the window open.** The held writes are not made: a quit is
not OK. That includes a write the window did not ask for (a change from
outside, the tip dismissal, the last update check time) made while it
was open.

**Undo.** None of these settings is undoable today (they are per-user,
outside the project and the history, #877), so Apply makes no undo step.
The issue body's "one command batch with one undo step" is not taken in
this PR: the brief limits Apply / OK to the existing setters.

**Search.** The kit searches what its pages draw through its own rows.
CamCraft's rows still draw through the form seam, so each row goes through
a small adapter (`settings_rows::row`) that makes the kit's public
`settings_search` calls in the order the kit's own blocks make them. A
row is found by its label or its help; a page's name finds its rows.

**Words.** The kit reads its own words by id (`prefs.search`,
`prefs.search_empty`, `prefs.restore_page_defaults`, `ui.close`). The kit
keeps the FIRST catalog list installed in a process, so CamCraft has one
list: `layout/kit_text.rs`, one block of ids for each kit surface, and
the one `solidcraft_ui_text::install` call. #6035 (the view compass) came
to main with a catalog of its own in `viewport_hud.rs`; this PR moves its
entry into the one list and has the compass install that list. The
Post dialog (#6087, a kit Window) installs the same list too, so its
close button reads "Close" whichever surface installs first. Tests:
every id a kit surface we draw reads (and every id our own code passes
to the kit's text calls) has a word, and the crate installs a catalog
from one place only. The dependency `solidcraft-ui-text` is main's (it
came with #6035); this PR adds no Cargo change. #6026, when it lands,
adds its ids to the same list.

**Unavoidable deviations, listed.**
- Enter in the window does not press OK: the kit's Preferences window
  turns Enter off for its fields (`Window::fields`) and uses Enter to open
  a search result. Esc is Cancel (a first Esc clears a search).
- The page icons are kit icon names that CamCraft's icon set does not hold
  yet (`prefs_appearance`, ...): they paint nothing until the icon set
  grows (#5889).
- Restore page defaults is shown on the read-only pages (Graphics device,
  About) too, where it does nothing: the kit shows it on every page.
- Enter, the read-only pages' Restore page defaults and the page icons
  are kit behaviour; no SolidCraft proposal is needed for them (they are
  the kit's design, not a gap). At 150 % UI scale on a 1280 x 720 screen
  the footer stays on the screen (pinned by the `ui_scale` test).

**Dropped.** Moving the rows onto the kit's own rows (`settings_block_hint`)
now: it changes every row's look and its accessible names, and it is the
pages part (the second PR, with the Appearance page after the kit bump
#5956). A kit option for apply-at-once hosts: the owner decided to conform.

**Cost to change later.** The snapshot is one struct (`SettingValues`); a
new setting on a page adds one field and one line in the restore.
