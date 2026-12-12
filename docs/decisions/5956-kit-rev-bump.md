## #5956 - SolidCraft kit and egui family move to rev feb7a6ce

**What was decided.** Every SolidCraft git pin (the egui 0.37 family and
winit in the root `[patch.crates-io]`, the `solidcraft-*` crates of
`crates/ui` and `crates/ui-kit`) moves from `93b055fe` (upstream main,
30 Nov 2026) to `feb7a6ceaafe7c436fd439ac3932cfeb60b3b636`, the head of
upstream SolidCraft main on 7 Dec 2026. It is the newest commit; it keeps
`vendor/egui` at 0.37.0 and `vendor/winit` at 0.30.13 (neither tree changed
between the two revs) and the same `rust-version = "1.95"`. The kit crates
go from 0.53.0 to 0.57.0, still MIT OR Apache-2.0; `assets/ui/LICENSES.md`
names the new rev.

The bump takes only what it forces:

- `solidcraft_theme::set_accent` and `accent()` are gone (upstream
  6872e8e355: an accent is now a per-theme `AccentRecipe`). CamCraft only
  ever cleared the override (`set_accent(None)`), so `publish` drops the
  call and its test drops the `accent()` assertion.
  `Tokens::with_accent` still exists and now runs `with_accent_recipe` with
  the default recipe, so `kit_palette` keeps calling it.
- `Tokens::card_fill` is new (upstream 25c0dfe96f, which also removed
  `table_fill()`; CamCraft never called it). The built-in palettes keep the
  old glass values. For a theme file `kit_palette` now sets
  `card_fill = derived_card_fill()`, upstream's default for a theme file that
  omits it; `publish_follows_the_ground` pins it.

**Supply chain.** `Cargo.lock` changes only in packages from the
SolidCraft git source. New: `solidcraft-ui-intent` 0.57.0 (MIT OR
Apache-2.0; deps `schemars`, `serde`, `serde_json`, `thiserror`, all
already locked) and `cad-mesh` / `cad-values` 0.1.0 (Apache-2.0, from
SolidCraft's vendored `solidcore/` workspace; dep `serde`). Gone: the second
copy of `solidcore`, `solidcore-convert`, `solidcore-record` and
`solidcore-tess` from the SolidCraft source (the kit no longer pulls the
kernel); CamCraft's own solidcore pin (NeoTech/solidcore `fa67b3f5`) is
unchanged. No crates.io package is added, removed or moved.

**Behaviour changes found upstream** (kit, theme, look and panel-layout
between the two revs; egui and winit unchanged):

| Upstream | Change | Effect on CamCraft |
|---|---|---|
| 25c0dfe96f | cards fill from `card_fill`; built-in values equal the old `table_fill` | none on the built-ins; a theme file gets the derived fill |
| 6872e8e355 | accent recipe; the default also tints manipulators and the add preview | none: CamCraft draws neither from the kit tokens |
| a895c3a92d | kit number fields accept a typed fraction (`3/4`, `1 1/2`) as its value | CamCraft's numeric fields (`fields_numeric::add`, every feed, depth, stepover, offset, tool and setup field) commit it, where the old rev refused it. The fraction is read in the field's display unit: `3/4` in an mm field is 0.75 mm, in an inch field 3/4 in (19.05 mm). `3/0`, `1/2/3` and an overflow are refused by name; the field range still clamps. Pinned by `egui_app::tests::numeric_fraction` |
| 4f281d6596, 69cc29fa42 | suggestion popups sized to the screen; menu heading drawing | small: popup sizing only |
| a30899ec1f, 2685f71fb4 | sketch dimension colours changed in Dark and Light | none: CamCraft has no sketch UI |
| others (ribbon gallery, principal axes, hover feature edge, nav bar, compass, assistant tab dots) | additions | none: not called |

No built-in token that CamCraft draws with (accent, panel, text, border,
control, radius, spacing, font) changed value, so the main window looks the
same in Dark and Light (screenshots in the PR).
Upstream also changed drawing code of kit controls without a token
change: a checked checkbox inks in `form_primary` (was `form_ink`), compact
buttons centre their glyph, the shortcut chip draws differently, and the
registry's dialog handle reads "OK" for "Done". Pixels of kit checkboxes
and buttons in dialogs can change; the main window renders byte-identical.

**Dropped.** Taking new kit features (the Appearance page, `CardSurface`,
table density) in this PR: they belong to their own slices (#5957, #5964).
An older rev: no reason, the newest one builds and keeps egui 0.37.

**Cost to change later.** One rev string in three manifests and the lock
file; the next bump reads the same four crates for changes.
