## #3164 - Split operation/stamp.rs along its domain seams, with every stamp byte-identical

- **What was decided:** `crates/app/src/operation/stamp.rs` (701 lines) is split
  into three child modules of `stamp`. The pattern is the same as the
  traverse-salt move to `stamp_traverse.rs` (#6021):
  - `stamp_source.rs`: the source digest (the Stock, Entity and Selection arms of
    `stamp_full`) and `write_sketch_digest`. `stamp` re-exports
    `write_sketch_digest`, so `boundary_sketch.rs` does not change.
  - `stamp_setup.rs`: the setup-frame inputs. These are the part alignment
    (#326), the stock source (#320), the spindle origin (#62), the WCS yaw and
    the rotary stated axis (#2772).
  - `stamp_status.rs`: `status_of` and `stale_reason`, re-exported unchanged at
    `crate::operation`.
  `stamp_full` calls the two writers at the exact places where their blocks were.
  The moved code is the old text. Only the sibling paths (`super::` becomes
  `super::super::`) and the hasher argument (`&mut h` becomes `h`) changed. No
  salt and no `GENERATOR_OUTPUT_VERSION` moves, so no saved cache reads Stale.
  `stamp.rs` is now 362 lines.
- **Why:** this is the 400-line-files rule. The seams are the ones that the code
  already has: what the source is, what the setup frame is, and the derived status.
- **Considered and dropped:**
  - The issue's example seam (the law salts apart from the source digests). The
    traverse salts already moved to `stamp_traverse.rs`. The salts that remain
    are short, scattered one-liners, and they are interleaved with inputs in the
    hash order, so moving them would split the order across files for little gain.
  - `crates/app/src/mcp/features.rs`, the issue's second item. It was already
    351 lines on this tree, so it was not touched.
- **Known gap:** no existing test reads the stamp of the rotary stated-axis
  branch (#2772). `tests/rotary_stated_axis.rs` checks the path and the refusals
  only. The branch moved verbatim. A later issue can add a Stale/Ok test that
  states an axis line on a generated rotary op.
- **Cost to change later:** low. The modules are private children of `stamp`.
