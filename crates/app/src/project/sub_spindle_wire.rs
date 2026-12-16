//! The written version of the sub-spindle keys (#4599): v104, conditional.
//! Provenance: our own project grammar (`project/file.rs`).

use super::*;

/// The version a save writes: [`SUB_SPINDLE_PROJECT_VERSION`] when a setup
/// states its work spindle or an operation is a Transfer, else the version
/// the file would write without them (#3406's rule, then #3368's).
pub(super) fn written_version(entities: &[EntityDto]) -> u32 {
    let ordinary = super::part_in_spindle_wire::written_version(entities);
    let states_spindle = entities
        .iter()
        .filter_map(|entity| entity.setup.as_ref())
        .any(|setup| setup.spindle.is_some());
    let holds_transfer = entities
        .iter()
        .filter_map(|entity| entity.operation.as_ref())
        .any(|op| matches!(op.params, ParamsDto::Transfer(_)));
    if states_spindle || holds_transfer {
        ordinary.max(SUB_SPINDLE_PROJECT_VERSION)
    } else {
        ordinary
    }
}
