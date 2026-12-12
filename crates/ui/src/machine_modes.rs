//! The ribbon's workspace modes and the undoable switch that mounts a mode.
//! Provenance: our own mode table over the shipped built-in library
//! (`camcraft_app::posting::MACHINES`); no vendor material consulted.

use camcraft_app::machine::Kind as MachineKind;
use camcraft_app::operation::KindInfo;
use camcraft_app::tools::ToolKind;

use crate::state::{CommandKind, State};

/// The ribbon's machine modes (the ribbon law): the workspace kind,
/// the Title-case caption it wears on the bar, and the built-in
/// library machine switching to it mounts. The names must exist in
/// `camcraft_app::posting::MACHINES` - the switch is a
/// `LoadBuiltinMachine`, never a bare field poke, so a mode change
/// rides undo exactly like the Setup pane's picker does. A mill's
/// reference is the plain VMC (the library's entry 0); the Tilt-head
/// 5-axis stays picker-only, because a mode says what the document
/// machines, not which five axes it owns. The table is explicit (one
/// reference per kind, named here); `machine_mode_tests` fails when a
/// kind with a shipped machine has no row, or a row mounts nothing.
pub(crate) const MACHINE_MODES: [(MachineKind, &str, &str); 7] = [
    (MachineKind::Mill, "Milling", "VMC 3-axis"),
    (MachineKind::Lathe, "Turning", "Lathe"),
    (MachineKind::MillTurn, "Mill-turning", "Mill-turn"),
    (MachineKind::Plasma, "Plasma cutting", "Tormach 1300PL"),
    (MachineKind::WireEdm, "Wire EDM", "Sodick ALC400G"),
    (MachineKind::SinkerEdm, "Sinker EDM", "Sinker EDM 3-axis (template)"),
    // #4081: a plain row; the 2D / 3D grouping of the switch is #4577.
    (MachineKind::Laser, "Laser cutting", "Grbl laser cutter (template)"),
];

/// Switch the document's workspace kind by mounting that kind's
/// reference machine. Selecting the active workspace leaves history unchanged.
pub(crate) fn set_machine_mode(state: &mut State, kind: MachineKind) {
    if camcraft_app::machine::kind_of(&state.world) == kind {
        return;
    }
    if let Some((_, caption, name)) = MACHINE_MODES.iter().find(|(k, _, _)| *k == kind) {
        state.pending.push_back(CommandKind::LoadBuiltinMachine(
            (*name).to_owned(),
        ));
        *state.status = format!("machine mode: {caption}");
    }
}

/// Whether `kind` belongs to at least one operation kind whose machine kind is
/// selectable in `modes` or already mounted on the document (`mounted`).
pub(crate) fn tool_kind_offered_for(
    kind: ToolKind,
    modes: &[(MachineKind, &str, &str)],
    mounted: &[MachineKind],
) -> bool {
    KindInfo::ALL.iter().any(|info| {
        info.accepts(kind)
            && (modes.iter().any(|(m, _, _)| info.admits(*m)) || mounted.iter().any(|m| info.admits(*m)))
    })
}

/// Whether `kind` should be offered in the catalog and New Tool dropdowns for
/// the current workspace (`MACHINE_MODES` or any machine mounted on `world`).
pub(crate) fn tool_kind_offered(world: &flecs_ecs::prelude::World, kind: ToolKind) -> bool {
    let mut mounted = vec![camcraft_app::machine::kind_of(world)];
    if let (_, Some(m)) = camcraft_app::machine::document_of(world) {
        mounted.push(camcraft_app::machine::kind(Some(&m)));
    }
    for s in camcraft_app::setup::names(world) {
        if let (_, Some(m)) = camcraft_app::machine::of_setup(world, Some(&s)) {
            mounted.push(camcraft_app::machine::kind(Some(&m)));
        }
    }
    tool_kind_offered_for(kind, &MACHINE_MODES, &mounted)
}
