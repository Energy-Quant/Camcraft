//! Draft, preview and undo invariants on CamCraft's recognized demonstration part.
use super::*;
use crate::surfaces;

fn demo_job() -> Job {
    let demo = surfaces::demo();
    Job::new(Arc::new(
        surfaces::recognize(&demo.meshes).expect("демо-деталь распознана"),
    ))
}

fn passes(job: &Job) -> &[[f32; 3]] {
    &job.overlay.as_ref().expect("видна грань").cuts
}

fn jaws() -> Accessories {
    Accessories {
        plate: true,
        jaws: true,
        ..Default::default()
    }
}

fn assert_unbuilt(job: &Job) {
    assert!(!job.setup.build);
    assert_eq!(job.motion, None);
    assert_eq!((job.segments, job.length_mm, job.seconds), (0, 0., 0.));
    let overlay = job.overlay.as_ref().unwrap();
    assert!(overlay.cuts.is_empty() && overlay.links.is_empty() && overlay.approaches.is_empty());
    assert_eq!(overlay.checked_fixture, Overlay::default().checked_fixture);
}

#[test]
fn build_and_edit_restore_passes_through_history() {
    let mut job = demo_job();
    assert!(job.setup.face.is_some());
    job.apply(Command::Build).unwrap();
    let original = passes(&job).to_vec();
    let length = job.length_mm;
    let feed = job.rates.as_ref().unwrap().feed;
    assert!(job.setup.build && length > 0.0);
    assert_eq!(job.segments * 2, original.len());
    assert!((job.seconds - length * 60.0 / feed).abs() < 1e-8);

    let mut cut = job.setup.cut;
    cut.ae *= 0.75;
    job.apply(Command::Cut(cut)).unwrap();
    assert!(!job.setup.build);
    assert!(passes(&job).is_empty());
    assert_eq!(job.seconds, 0.0);
    job.apply(Command::Undo).unwrap();
    assert!(job.setup.build);
    assert_eq!(passes(&job), original.as_slice());
    job.apply(Command::Redo).unwrap();
    assert_eq!(job.setup.cut, cut);
    assert!(passes(&job).is_empty());
}

#[test]
fn clear_preserves_selection_and_assembly_is_a_view() {
    let mut job = demo_job();
    let face = job.setup.face;
    job.show_assembly(true).unwrap();
    assert!(job.assembly_visible());
    let doc = job.overlay.as_ref().unwrap().isolated.as_ref().unwrap();
    assert!(doc.radius.is_finite() && doc.radius > 0.0 && doc.center.z > 0.0);
    assert!(!job.can_undo());

    job.apply(Command::Build).unwrap();
    assert!(!job.assembly_visible());
    let before = job.overlay.clone().unwrap();
    job.apply(Command::Clear).unwrap();
    let after = job.overlay.as_ref().unwrap();
    assert_eq!(job.setup.face, face);
    assert_eq!(after.fill, before.fill);
    assert_eq!(after.edges, before.edges);
    assert!(after.cuts.is_empty());
    job.apply(Command::Undo).unwrap();
    assert_eq!(passes(&job), before.cuts.as_slice());
}

#[test]
fn refusal_does_not_change_committed_draft_or_history() {
    let mut job = demo_job();
    job.apply(Command::Build).unwrap();
    let built = job.setup;
    let old = job.overlay.clone().unwrap();
    let mut invalid = built.cut;
    invalid.ae = f64::NAN;
    assert!(job.apply(Command::Cut(invalid)).is_err());
    assert!(job.apply(Command::Select(Some(usize::MAX))).is_err());
    assert_eq!(job.setup, built);
    assert!(Arc::ptr_eq(&old, job.overlay.as_ref().unwrap()));

    job.apply(Command::Undo).unwrap();
    assert!(!job.setup.build);
    assert!(!job.can_undo());
    assert!(job.can_redo());
    let wall = job
        .part
        .faces
        .iter()
        .position(|face| !face.eligible)
        .unwrap();
    job.apply(Command::Select(Some(wall))).unwrap();
    assert!(!job.can_redo());
    assert!(job.apply(Command::Build).is_err());
    assert_eq!(job.setup.face, Some(wall));
    assert!(passes(&job).is_empty());
    assert_eq!(job.length_mm, 0.0);
}

#[test]
fn axes_reset_the_profile_and_cannot_restore_a_planar_build() {
    let mut job = demo_job();
    job.apply(Command::Build).unwrap();
    let built = job.setup;
    for axes in [Axes::Four, Axes::Indexed, Axes::Five] {
        job.apply(Command::Axes(axes)).unwrap();
        let setup = job.setup;
        assert_eq!(setup.profile, Profile::new(Process::Mill(axes)));
        assert_unbuilt(&job);
        assert!(job.apply(Command::Build).is_err());
        assert!(
            Job::restore(
                job.part.clone(),
                Setup {
                    build: true,
                    ..setup
                }
            )
            .is_err()
        );
        let loaded = Job::restore(job.part.clone(), setup).unwrap();
        assert_eq!(loaded.setup, setup);
        assert!(!loaded.can_undo() && !loaded.can_redo());
        job.apply(Command::Undo).unwrap();
        assert_eq!(job.setup, built);
        assert!(job.segments > 0 && job.motion.is_some());
    }
    let profile = Profile::new(Process::Turn);
    assert!(job.apply(Command::Profile(profile)).is_err());
    assert!(Job::restore(job.part.clone(), Setup { profile, ..built }).is_err());
    assert!(
        Job::restore(
            job.part.clone(),
            Setup {
                face: Some(usize::MAX),
                ..built
            }
        )
        .is_err()
    );
    assert_eq!(job.setup, built);
}

#[test]
fn strategy_and_workholding_go_through_the_same_history() {
    let mut job = demo_job();
    job.apply(Command::Build).unwrap();
    let original = job.setup;
    job.apply(Command::Strategy(Strategy::Cross)).unwrap();
    assert_unbuilt(&job);
    job.apply(Command::Build).unwrap();
    let cuts = passes(&job).to_vec();
    assert!(cuts.as_chunks::<2>().0.iter().all(|[p, q]| p[0] == q[0]));
    let built = job.setup;
    assert_eq!(job.motion.unwrap().fixture_count, 0);
    let restored = Job::restore(job.part.clone(), built).unwrap();
    assert_eq!(restored.overlay.unwrap().cuts, cuts);
    assert_eq!(restored.seconds, job.seconds);

    job.apply(Command::Accessories(jaws())).unwrap();
    assert_unbuilt(&job);
    job.apply(Command::Undo).unwrap();
    assert_eq!(job.setup, built);
    assert_eq!(passes(&job), cuts.as_slice());
    job.apply(Command::Redo).unwrap();
    assert_eq!(job.setup.accessories, jaws());
    assert_unbuilt(&job);
    for _ in 0..3 {
        job.apply(Command::Undo).unwrap();
    }
    assert_eq!(job.setup, original);
}

#[test]
fn low_jaws_preserve_cuts_and_rebuild_transfers_after_reopen_and_clear() {
    let mut job = demo_job();
    job.apply(Command::Strategy(Strategy::Cross)).unwrap();
    job.apply(Command::Build).unwrap();
    let cuts = passes(&job).to_vec();
    job.apply(Command::Accessories(jaws())).unwrap();
    assert_unbuilt(&job);
    job.apply(Command::Build).unwrap();
    let stats = job.motion.unwrap();
    assert_eq!(stats.fixture_count, 3);
    assert!(stats.moves > 0 && stats.link_mm > 0. && stats.plunge_mm > 0. && stats.plunge_s > 0.);
    let overlay = job.overlay.clone().unwrap();
    assert_eq!(overlay.cuts, cuts);
    assert!(!overlay.links.is_empty() && !overlay.approaches.is_empty());
    assert_ne!(overlay.checked_fixture, Overlay::default().checked_fixture);

    let restored = Job::restore(job.part.clone(), job.setup).unwrap();
    assert_eq!(restored.motion, Some(stats));
    let reopened = restored.overlay.unwrap();
    assert_eq!(reopened.cuts, cuts);
    assert_eq!(reopened.links, overlay.links);
    assert_eq!(reopened.approaches, overlay.approaches);
    assert_eq!(reopened.checked_fixture, overlay.checked_fixture);

    job.apply(Command::Clear).unwrap();
    assert_unbuilt(&job);
    assert!(!job.overlay.as_ref().unwrap().fixture.is_empty());
    job.apply(Command::Undo).unwrap();
    assert_eq!(job.motion, Some(stats));
    assert_eq!(passes(&job), cuts.as_slice());
    job.apply(Command::Redo).unwrap();
    assert_unbuilt(&job);
}

#[test]
fn raised_jaws_refuse_contact_without_publishing_staged_cuts_or_transfers() {
    let mut job = demo_job();
    job.apply(Command::Accessories(jaws())).unwrap();
    job.apply(Command::Build).unwrap();
    let low = job.setup;
    let stats = job.motion.unwrap();
    job.apply(Command::Accessories(Accessories {
        jaw_height: 150.,
        ..jaws()
    }))
    .unwrap();
    assert_unbuilt(&job);
    let high = job.setup;
    let old = job.overlay.clone().unwrap();
    let refusal = job.apply(Command::Build).unwrap_err();
    assert!(refusal.contains("губк"), "{refusal}");
    assert_eq!(job.message, refusal);
    assert_eq!(job.setup, high);
    assert!(Arc::ptr_eq(&old, job.overlay.as_ref().unwrap()));
    assert_unbuilt(&job);
    assert!(
        Job::restore(
            job.part.clone(),
            Setup {
                build: true,
                ..high
            }
        )
        .is_err()
    );

    job.apply(Command::Undo).unwrap();
    assert_eq!(job.setup, low);
    assert_eq!(job.motion, Some(stats));
    job.apply(Command::Redo).unwrap();
    assert_eq!(job.setup, high);
    assert_unbuilt(&job);
}

#[test]
fn clearance_is_bounded_and_only_a_change_invalidates_the_plan() {
    let mut job = demo_job();
    assert_eq!(job.setup.clearance_mm, 5.);
    assert!(job.bounds.get().is_none());
    job.apply(Command::Build).unwrap();
    let built = job.setup;
    let stats = job.motion.unwrap();
    let top = job.bounds.get().copied().flatten().unwrap().max.z;
    assert!((stats.safe_z - (top + built.cut.ap + 5.)).abs() < 1e-5);
    let old = job.overlay.clone().unwrap();
    job.apply(Command::Clearance(5.)).unwrap();
    for clearance_mm in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.999, 100.001] {
        assert!(job.apply(Command::Clearance(clearance_mm)).is_err());
        let invalid = Setup {
            clearance_mm,
            build: false,
            ..built
        };
        assert!(Job::restore(job.part.clone(), invalid).is_err());
    }
    assert_eq!(job.setup, built);
    assert_eq!(job.motion, Some(stats));
    assert!(Arc::ptr_eq(&old, job.overlay.as_ref().unwrap()));

    job.apply(Command::Clearance(1.)).unwrap();
    assert_unbuilt(&job);
    job.apply(Command::Undo).unwrap();
    assert_eq!(job.setup, built);
    assert_eq!(job.motion, Some(stats));
    job.apply(Command::Redo).unwrap();
    assert_eq!(job.setup.clearance_mm, 1.);
    assert_unbuilt(&job);
    job.apply(Command::Clearance(100.)).unwrap();
    job.apply(Command::Build).unwrap();
    assert!((job.motion.unwrap().safe_z - stats.safe_z - 95.).abs() < 1e-5);
}

#[test]
fn holder_envelope_covers_the_validated_stack_and_requires_a_catalog_match() {
    let cut = Cut::default();
    let length = tooling::rates(cut).unwrap().total_length;
    let (min_z, max_z, radius) = tooling::holder_envelope(cut).unwrap();
    assert!(min_z.is_finite() && min_z <= cut.stickout);
    assert!(max_z.is_finite() && max_z >= length);
    assert!(radius.is_finite() && radius > 0.);
    let unknown = Cut {
        holder: usize::MAX,
        ..cut
    };
    assert!(tooling::holder_envelope(unknown).is_err());
}
