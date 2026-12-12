## #6078 - Judge the axis-top post against compile-time SHA-256 digests, not the data-dir copy

**What was decided:** Replace `posting::builtin_post_text(name)` in `crates/app/src/operation/first_traverse_entry.rs::shipped` with a compile-time `(name, byte length, SHA-256)` table (`SHIPPED_AXIS_TOP_DIGESTS`) computed by a pure `const fn` FIPS 180-4 SHA-256 over `include_bytes!("../../../../assets/posts/heidenhain-klartext.cps")`. Pin the table against every post in `posting::BUILTINS` with a unit test (`every_shipped_axis_top_post_matches_its_compiled_digest`), and pin both length-changing and same-length in-place data-directory edits in `crates/app/tests/klartext_builtin/axis_top_traverse.rs`.

**Why:** Comparing against `builtin_post_text` compared the runtime data-directory copy with itself. A user who edited `heidenhain-klartext.cps` in place, kept `traverseAtAxisTop = true`, and removed `L M140 MB MAX` still passed `shipped()` and loosened the live first-traverse recheck (#5769) past far fixtures above the clearance height. A compile-time `const fn` SHA-256 digest binds the trust check to the exact bytes shipped with the build, keeps #2282 intact (desktop binaries hold only 32-byte digests, not compiled-in `.cps` script text), adds no `build.rs` or new crate dependency, and avoids recompiling `camcraft-app` when unrelated post scripts change.

**What was considered and dropped:**
- Recording the data-directory edit case as a known limit in `docs/decisions/5769-live-first-traverse-recheck.md` and `assets/posts/AGENTS.md` (leaves the safety-floor loosening open).
- Compiling full post script texts into desktop binaries via `include_str!` (breaks the #2282 rule that desktop executables hold no compiled-in post scripts).
- Hashing all 28 shipped posts at compile time (rebuilds `camcraft-app` when unrelated posts change and runs ~1.25 MB through `rustc` CTFE even though only posts declaring `traverseAtAxisTop = true` can satisfy `shipped(text) && declares(text)`).
- Generating digests from a `build.rs` or adding a hashing crate (introduces build-script review surface or a new dependency for an 80-line standard algorithm).

**Cost to change later:** Low; contained to `crates/app/src/operation/first_traverse_entry.rs` (`SHIPPED_AXIS_TOP_DIGESTS`). Adding a second shipped post that declares `traverseAtAxisTop = true` adds one table row (enforced by `every_shipped_axis_top_post_matches_its_compiled_digest`) alongside its posting test of the real entry order.
