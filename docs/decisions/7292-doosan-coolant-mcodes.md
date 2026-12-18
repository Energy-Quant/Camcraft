## #7292 - Doosan DNM coolant words: M07 is through-spindle coolant, M88 is spindle low clamp

**Decided:** The two Doosan DNM machine files state the DN Solutions Operation
Manual MV0009OPE241 Part 5 M-code table (printed pp. 174-175): M07 = THROUGH
THE SPINDLE COOLANT ON, M08 = flood on, M09 = coolant off, M12 = shower on,
M88 = SPINDLE LOW CLAMP, M89 = SPINDLE HIGH CLAMP. Both files
(`assets/machines/doosan-dnm.mch`, `assets/machines/doosan-dnm-3axis.mch`) now
carry:

    { "name": "Flood",       "mCode": "M8"  }
    { "name": "Through-tool","mCode": "M07" }

and state NO `Mist` entry: the table lists no mist code, and the two ways to
write one are both wrong. A codeless `Mist` blocks Save / Save As in the machine
editor (`machine::draft::codeless_coolants`, #869), and the code a user then
enters to clear that refusal is `M7` - the through-spindle word - which is the
same defect in another place. With no entry at all, `coolantFor("mist")` falls
through to its by-name refusal and posts nothing.

`assets/posts/doosan-dnm.cps` no longer *pairs* a pump-off word at all: the
section end writes the fixed M9 and nothing else. Instead the post **refuses**
every code this control gives another function to, by name, before it reaches
the stream (`coolantRefusal`). That guard exists because the machine data is not
the only copy: a project file keeps its own copy of the machine, so a project or
a user machine file saved from the old Doosan files still says
`Through-tool: M88` and `Mist: M7` after the shipped files are corrected.
`coolantFor` now resolves the ask (`coolantResolve`) and then vets the resolved
code: `M88` (SPINDLE LOW CLAMP) and `M89` (SPINDLE HIGH CLAMP) are refused for
every ask, and `M7`/`M07` is refused for every ask other than `through-tool`,
each with a message that names the word, says what the manual gives it as, and
tells the operator to load the Doosan machine again. Nothing is posted. The
post's header and coolant comment block now cite the Part 5 table and state
that, which makes the header's claim true rather than aspirational.

Tests: `doosan_dnm_through_spindle_coolant_modes` asserts M07 on, no M88, no
M89, M9 off. Three pins carry the refusals:
`mist_ask_on_the_shipped_doosan_files_is_refused_by_name_and_posts_no_m7`,
`a_saved_machine_still_stating_m88_coolant_is_refused_by_name_and_posts_no_m88_or_m89`
and `a_saved_machine_still_stating_m7_mist_is_refused_by_name_and_posts_no_m7`
(the last two post a machine whose coolant table is the pre-#7292 one).
`machine::shipped_inventory::every_doosan_dnm_file_states_the_manuals_coolant_words`
pins both `.mch` files' list at exactly `[("Flood","M8"),("Through-tool","M07")]`
and asserts no entry is codeless, so setting M88 back fails there and a codeless
coolant cannot come back either.

**Why:** a safety defect, not a wording one. The files said M88 meant
through-spindle coolant, so a through-tool ask posted M88, and on a real DNM
M88 clamps the spindle low while the program believes coolant is flowing. The
manual is the authority (`assets/AGENTS.md`: the machine is truth, from its own
manual) and the two earlier readings of it - "M07 is mist" and "M88 is TSC" -
are what the disputed header cited. Correcting the shipped files is not enough
on its own, because the machine travels inside every saved project: the post's
refusal is what covers those, and it is why no M88 or M89 can reach the stream
from this post at all. Nothing in this change moves a golden: the shipped Doosan
goldens ask for flood (M8/M9) only, and they still post byte-identical. Only
these two `.mch` files use this post; `millturn.mch` and `tormach-1500mx.mch`
keep their own M88 / M207 through-spindle words, which are correct for those
controls, and they are posted by other posts, so this guard reaches neither.

**Considered and dropped:**

- **Map Mist to M12 (shower).** Dropped. M12 turns the shower on, a different
  function from mist, and the table gives no mist word at all. Posting a shower
  word for a mist ask would repeat the same class of error in a smaller place.
  The ask is refused by name - visible to the operator - instead of guessed.
- **Keep a codeless `Mist` entry in the files.** Dropped after review. The
  grammar allows it (`assets/machines/AGENTS.md`), but the machine editor's
  `codeless_coolants` refusal (#869) turns it into a Save / Save As block, whose
  suggested repair is to type a code - and the code a user types for mist is
  M7, the through-spindle word. Shipped data must not put a user in front of
  that choice.
- **Keep the derived pump-off pair (`coolantThroughWord` writing M89 only where
  the through-tool word is M88).** Dropped. It kept a clamp word reachable from
  a stale machine file - the exact gap this issue is about - to serve a
  Haas-style pump that no Doosan machine file states. The stop pair is the
  fixed M9 everywhere else; refusing the alien code is the smaller, safer rule.
- **A per-machine `mCodeOff` schema key.** Dropped. It would let a file state
  its own stop pair, the honest general fix for controls that pair auxiliary
  pumps, but it is a schema change (`Coolant`, the machine editor, the script
  mirror, the validator) for one post's one word, and no machine on this post
  needs one.

**Known mismatch, left as it is:** the shared g-code readback still reads M7 as
mist-on and M88/M89 as through-spindle coolant on/off
(`crates/gcode/src/block_codes.rs:196-233`, and the explain table's
`M7: "MIST COOLANT ON"` in `crates/post/src/post/explain.rs:70`). That reading
is generic-control, not Doosan, and reading a posted Doosan program back would
describe its M07 as mist. It is out of scope here: the readback is shared with
every dialect and nothing in this issue posts a Doosan program back through it.
A Doosan-specific reading belongs in `explainWords`, as a separate change.

**Cost to change later:** low. One coolant-list line per `.mch` file, one guard
function and one wrapper in `doosan-dnm.cps`, and four tests. A future
per-machine `mCodeOff` key or a Doosan-aware readback slots in beside the guard
without moving it.
