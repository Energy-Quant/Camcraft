## #7030 - A custom title bar and multi-document application bar

CamCraft will implement the enhancement in six stacked draft PRs. The first
PR starts from `main`. Each later PR starts from the previous PR's branch.
Only the first PR is made ready at one time. A parent merges before its child
is refreshed, gated, reviewed and made ready.

The final row will contain Home, File, Save, Undo, Redo, document tabs, `+`,
Update, Donate, Discord, Assistant, Settings, Help, Report, the version, and
the Windows caption controls. Home and `+` will both open the Start page. Help
will contain the CamCraft website link.

The stack is:

1. The title-bar contract, geometry tests and decision.
2. The Windows native frame, caption output dispatch and fallback.
3. The multi-document lifecycle, jobs, AI ownership and live MCP calls.
4. The document tab strip, overflow and the visible `+` glyph.
5. The composed application bar and caption controls.
6. Community links, Help, artwork, accessibility and final records.

The first commit adds a platform-independent title-bar contract to
`camcraft-ui-kit`. Later commits add the Windows native frame, document
slots, tab strip, application bar, and the remaining links and records.
The active document stays directly in `State`. Inactive documents move into
slots, and switching moves a slot into the active fields instead of cloning
a Flecs world or history.

The title-bar primitives adapt the generic parts of SolidCraft
`window_chrome.rs` and `window_chrome/caption.rs` at
`f6c96216790db2919f160f531981975550bf5c6c`. The maintainer recorded permission
to use the SolidCraft UI, and SolidCraft licenses these files under MIT OR
Apache-2.0. CamCraft selects Apache-2.0 for the copied primitives. No
SolidCraft branding, artwork, theme, icon, native frame, or complete app-bar
UI is copied by this first commit.

The final application bar uses the existing SolidCraft kit as a layout host,
but CamCraft owns the control descriptions, glyphs, link actions, and
document strip. Update appears only for a newer release. Donate and Discord
use their existing CamCraft URLs. Discord follows SolidCraft's icon-only
pill: SolidCraft's exact Discord service-mark path at commit
`f6c96216790db2919f160f531981975550bf5c6c`, used with the recorded maintainer
permission. It is white on blurple, with its accessible label and tooltip kept.
Assistant sends a dock `LayoutRequest`.
Help opens only `https://www.camcraft.cc/`. Report moves from the status
strip; Debug info remains there.

The second commit adds a CamCraft-owned main-window WNDPROC. It retains the
native resize frame, caption drag, double-click maximize, Windows 11
maximize-button hit, DPI resize response, title-bar information, and
auto-hide taskbar adjustment. Explicit OpenGL startup and hook failure keep
the system title bar. The UI-kit caption registry forwards the native
pointer, press, and right-click input back into egui.

The isolated native-frame stage keeps the decorated Windows frame by default.
It still installs the hook on supported Windows backends; without published
caption geometry it leaves native maximize and title-bar menu messages to
Windows. The in-app bar state stays off until a later stage draws and answers
the caption and can remove those decorations. An automatic OpenGL fallback
uninstalls the hook. If another
subclass is current, the hook leaves it in place and retains its saved
procedure for forwarding until destruction. Non-Windows viewport commands
remain with egui-winit; only Windows minimize uses the direct Win32 path,
with egui-winit as the fallback if the native handle is unavailable.

The multi-document commit parks a complete inactive `State` in a move-only
slot behind a stable document ID. Switching exchanges the states and moves
only application-wide settings back into the newly active state. This keeps
World, History, imports, generation, playback, AI history, and pending tool
work paired without cloning or reconnecting them. File-picker results carry
their initiating document ID. New and Open no longer discard the current
document: they create a tab unless an untouched blank can be reused. Close
and Quit own the unsaved guard, and Quit asks for every dirty tab.

The tab strip owns click, close, middle-click close, read-only, dirty,
overflow, and Start-page actions. Its `+` control follows the last visible tab.
When tabs overflow, the overflow button follows the tabs and the `+` follows
that button. The live MCP server adds
`list_documents`, `activate_document`, and `close_document` alongside the
normal app tools. Close uses the same dirty-document guard and reports that a
user question is waiting instead of silently discarding data.

The updater follows SolidCraft's visible contract: a startup check runs on
every native launch, a failed request does not advance the successful-check
timestamp, and the bar says `Update to <version>` when it has room. GitHub API
rate limits fall back to the public latest-release redirect, which is accepted
only when it names a CamCraft release tag.

Six PRs were chosen because the maintainer wants smaller review contexts for
both people and agents. Each PR has one clear concern and can stop without
exposing a later stage. The integration branch proves the complete tree before
the stack is published. Each PR gets its focused tests and quick gate. The
final branch gets one end-to-end light gate.

Alternative considered and dropped:

- One PR. This keeps the complete feature in one review, but its UI, Win32,
  document-lifecycle and agent-surface changes are too broad for the
  maintainer's requested review and agent contexts.
- A direct port of the full SolidCraft UI kit. That would bring unrelated
  state, themes, branding assumptions, and a large dependency graph.
- Opening a blank project directly from `+`. The agreed behavior follows
  SolidCraft: `+` and Home open the Start page.

If one stage becomes unsafe to review, split its implementation before that PR
opens. Keep the document lifecycle separate from the visual application-bar
work after the active-document ownership contract is stable. A later platform
choice can replace the rendering layer, but the document ownership and
unsaved-work tests must remain.
