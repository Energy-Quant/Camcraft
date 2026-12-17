## #7249 - AGIECUT CLASSIC 2S: published taper, threading and Z stroke

**Decided:** `agiecut-classic-2s.mch` now states `edm.max_taper_deg: 30.0`,
`edm.awt: true` and `stroke: 256.0` on Z. The description says that the
maker gives the 30 degrees at 100 mm work height, and that a taller part can
take less. The values are those that issue #7249 cites from the AGIE
technical data C2.1 (June 2002, page 4), the same document that the file
already names.

**Why:** absent is not zero. Without `max_taper_deg` each taper on this
machine was refused for a missing limit, not for the machine's own limit.
The Agie Wire EDM job still refuses each non-zero taper
(`crates/app/src/operation/agie_profile.rs`), so no posted output changes.

**Dropped:** a work-height field for the taper limit. The machine grammar has
no such key, and a new key is a grammar change; the height stays in the
description text. The limit is not scaled down for a taller part: the file
states the published value only.

**Cost to change later:** one line in the machine file and its pins
(`crates/app/tests/machine_library.rs`,
`crates/post/tests/post_engine/shipped_strokes.rs`).
