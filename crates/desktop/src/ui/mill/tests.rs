//! Native milling UI regression checks for the CamCraft workbench.

use super::{
    Axes, Choice, Cmd, Command, Cut, Draft, Edit, Extra, Field, Job, Page, layout, tooling,
};
use crate::{strategy::Strategy, surfaces};

fn demo_job() -> Job {
    let part = surfaces::recognize(&surfaces::demo().meshes).unwrap();
    Job::new(std::sync::Arc::new(part))
}

#[test]
fn dirty_tracks_the_saved_plan_not_the_history_cursor() {
    let job = demo_job();
    let cut = job.setup.cut;
    let mut draft = Draft {
        saved: Some(job.plan().clone()),
        job: Some(job),
        ..Draft::default()
    };
    assert!(!draft.dirty());
    draft.edit = Some(Edit::new(Field::Speed, cut));
    assert!(draft.dirty());
    draft.edit = None;
    draft.job.as_mut().unwrap().show_assembly(true).unwrap();
    assert!(!draft.dirty());
    draft
        .job
        .as_mut()
        .unwrap()
        .apply(Command::Axes(Axes::Five))
        .unwrap();
    assert!(draft.dirty());
    draft.job.as_mut().unwrap().apply(Command::Undo).unwrap();
    assert!(!draft.dirty());
    draft.saved = None;
    assert!(draft.dirty()); // An unsaved draft still has a redo branch.
    draft.job.as_mut().unwrap().apply(Command::Redo).unwrap();
    draft.saved = draft.job.as_ref().map(|j| j.plan().clone());
    assert!(!draft.dirty()); // Saving need not delete undo history.
}

#[test]
fn dirty_tracks_chain_edits_even_when_active_recipe_matches_save() {
    let mut job = demo_job();
    job.apply(Command::Append).unwrap();
    let saved = job.plan().clone();
    let active_setup = job.setup;
    let first = job.plan().operations[0].id;
    let second = job.plan().operations[1].id;
    job.apply(Command::Activate(first)).unwrap();
    job.apply(Command::Strategy(Strategy::Cross)).unwrap();
    job.apply(Command::Activate(second)).unwrap();
    assert_eq!(job.setup, active_setup);
    let draft = Draft {
        saved: Some(saved),
        job: Some(job),
        ..Draft::default()
    };
    assert!(draft.dirty());
}

#[test]
fn task_commands_keep_their_context_and_catalog_is_page_local() {
    let setup = demo_job().setup;
    let accessories = Cmd::Apply(Command::Accessories(setup.accessories));
    assert_eq!(accessories.page(Page::Construct), Page::Construct);
    assert_eq!(accessories.page(Page::Fixture), Page::Fixture);
    assert_eq!(
        Cmd::Apply(Command::Profile(setup.profile)).page(Page::Post),
        Page::Post
    );
    assert_eq!(
        Cmd::Apply(Command::Strategy(setup.strategy)).page(Page::Paths),
        Page::Paths
    );
    assert_eq!(Cmd::Apply(Command::Build).page(Page::Home), Page::Home);
    assert_eq!(Cmd::Choose(Choice::Tool, 0).page(Page::Cut), Page::Tool);
    let draft = Draft {
        extra: Some((Page::Tool, Extra::Options(Choice::Holder))),
        ..Draft::default()
    };
    assert!(draft.expanded(Page::Tool).is_some());
    assert!(draft.expanded(Page::Mcp).is_none());
    assert!(draft.expanded(Page::Cut).is_none());
}

#[test]
fn build_hint_refuses_unsupported_axes_but_accepts_a_valid_plate() {
    let mut job = demo_job();
    assert!(layout::build_blocker(&job).is_none());
    for axes in [Axes::Four, Axes::Indexed, Axes::Five] {
        job.apply(Command::Axes(axes)).unwrap();
        assert!(layout::build_blocker(&job).unwrap().contains(axes.label()));
        assert!(job.apply(Command::Build).is_err());
        assert!(!job.setup.build);
    }
    job.apply(Command::Axes(Axes::Three)).unwrap();
    let mut fixture = job.setup.accessories;
    fixture.plate = true;
    job.apply(Command::Accessories(fixture)).unwrap();
    assert!(layout::build_blocker(&job).is_none());
    assert!(job.apply(Command::Build).is_ok());
}

#[test]
fn material_change_preserves_physical_setup() {
    let mut c = Cut::default();
    c.holder = (0..tooling::holders().len())
        .find(|&i| i != c.holder && tooling::fits(c.tool, i))
        .unwrap();
    c.stickout += 1.;
    c.coolant = 1;
    c.ae = 1.5;
    c.plunge_pct = 30.;
    let new = Choice::Material.change(c, 1).unwrap();
    let p = tooling::preset(c.tool, 1).unwrap();
    assert_eq!(
        new,
        Cut {
            material: 1,
            vc: p.vc,
            fz: p.fz,
            ..c
        }
    );
    assert!(tooling::rates(new).is_ok());
}

#[test]
fn build_hint_tracks_a_missing_predecessor_and_clears_on_rebuild() {
    let mut job = demo_job();
    job.apply(Command::Append).unwrap();
    let (page, why) = layout::correction(&job).unwrap();
    assert_eq!(page, Page::Paths);
    assert!(why.contains("010") && why.contains("020"));
    job.apply(Command::Activate(1)).unwrap();
    job.apply(Command::Build).unwrap();
    job.apply(Command::Activate(2)).unwrap();
    assert!(layout::build_blocker(&job).is_none());
}
