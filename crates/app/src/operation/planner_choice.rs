//! The person's planner choice (#7382): the Settings control
//! "DEBUGGING V2 PATHS" picks the path kernel (v2) in place of the old
//! planners (v1) for the phase-1 kinds. The shell keeps the choice in its
//! per-user settings file and puts it on its world as a singleton; the
//! project file never stores it (no project reader or writer names it).
//! Every generation reads it at [`super::collect_job`], so a change takes
//! effect at the next generate, with no restart.
//!
//! `CAMCRAFT_PLANNER` (the one switch of #4055, read one time per process,
//! #4407) overrides the choice, for CI and tests: when it is set, this
//! module lets the switch decide. Under v2, a phase-1 kind that the kernel
//! does not plan yet is refused by name - never a silent v1 fallback.
//! Provenance: our own design, specced from issue #7382.

use std::sync::OnceLock;

use flecs_ecs::core::WorldGet;
use flecs_ecs::prelude::*;

use camcraft_motion::pathkernel::{PLANNER_ENV, PlannerEngine};

use super::{GenError, OpType};

/// The exact label of the Settings control (#7382).
pub const DEBUG_V2_PATHS: &str = "DEBUGGING V2 PATHS";

/// The world's planner choice (a singleton). Absent reads as v1.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlannerChoice {
    /// True: the path kernel (v2) plans the phase-1 kinds.
    pub v2: bool,
}

/// The choice on `world`: false (v1) when the shell never set one.
#[must_use]
pub fn planner_choice(world: &World) -> bool {
    world.try_get::<&PlannerChoice>(|c| c.v2).unwrap_or(false)
}

/// Put the person's choice on `world`. For the shell only; it calls this
/// for each world it generates from.
pub fn set_planner_choice(world: &World, v2: bool) {
    world.set(PlannerChoice { v2 });
}

/// The engine that `CAMCRAFT_PLANNER` names, when the variable is set to
/// a value that is not empty: it then overrides the Settings choice. Read
/// one time per process, as the switch itself (#4407).
#[must_use]
pub fn planner_env_override() -> Option<PlannerEngine> {
    static OVERRIDE: OnceLock<Option<PlannerEngine>> = OnceLock::new();
    *OVERRIDE.get_or_init(|| {
        let raw = std::env::var_os(PLANNER_ENV).map(|v| v.to_string_lossy().into_owned());
        override_of(raw.as_deref())
    })
}

/// The override that a value of `CAMCRAFT_PLANNER` gives: none when unset
/// or empty, else the engine it names, read as the switch reads it
/// ([`super::PlannerSelection`], #4878): v2 when it names at least one
/// kind (`new`, `pocket`), else v1 (`old`, or only unknown names).
#[must_use]
pub fn override_of(raw: Option<&str>) -> Option<PlannerEngine> {
    let raw = raw.filter(|v| !v.trim().is_empty())?;
    let (sel, _) = super::PlannerSelection::parse(Some(raw));
    Some(if sel.kinds().is_empty() { PlannerEngine::Old } else { PlannerEngine::New })
}

/// The engine that plans a job when the override is `env` and the
/// Settings choice is `v2`: the variable wins when set.
#[must_use]
pub fn effective_engine(env: Option<PlannerEngine>, v2: bool) -> PlannerEngine {
    env.unwrap_or(if v2 { PlannerEngine::New } else { PlannerEngine::Old })
}

/// Refuse `kind` by name when the Settings choice selects v2 and `kind` is
/// a phase-1 kind. The dispatch takes the engine of each kind from
/// `CAMCRAFT_PLANNER` only ([`super::planner_engine_for`]); the Settings
/// choice gives no kind to the path kernel yet, so each phase-1 kind is
/// refused here - never run on v1 in silence (#4895 sync 4). With `env`
/// set, the switch of [`super::check_engine`] decides at the run instead
/// (it names the variable), so this passes.
pub fn check_choice(kind: OpType, env: Option<PlannerEngine>, v2: bool) -> Result<(), GenError> {
    if env.is_some() || !v2 || !super::PHASE1_KINDS.contains(&kind) {
        return Ok(());
    }
    Err(GenError::Invalid(format!(
        "the new path planner does not plan {kind} yet (Settings: {DEBUG_V2_PATHS} is on) - turn {DEBUG_V2_PATHS} off for the old planner"
    )))
}

/// What the Settings control shows while `CAMCRAFT_PLANNER` overrides it
/// (`env` set): its state (on for v2) and why it cannot be changed. None:
/// the control is the person's.
#[must_use]
pub fn override_shown(env: Option<PlannerEngine>) -> Option<(bool, String)> {
    let engine = env?;
    let v = if engine == PlannerEngine::New { "v2" } else { "v1" };
    Some((
        engine == PlannerEngine::New,
        format!("{PLANNER_ENV}={} overrides this setting: {v} plans the toolpaths.", engine.name()),
    ))
}

/// [`check_choice`] with the override of this process and the choice on
/// `world`: the one call of [`super::collect_job`].
pub fn check_world(world: &World, kind: OpType) -> Result<(), GenError> {
    check_choice(kind, planner_env_override(), planner_choice(world))
}
