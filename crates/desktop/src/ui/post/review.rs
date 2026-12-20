//! Static A/C inspection of the current part, from CamCraft's local HNC review brief.
use crate::{
    mill::{Command, Job},
    post::{Axes, Pair, Profile},
    types::{Mode, Scene, View},
    ui::{Desktop, ribbon::Page, sessions::Tab},
};
use gpui::{Context, Window};

pub(in crate::ui) fn machine_view(view: View) -> bool {
    matches!(view, View::Machine | View::Table)
}

fn selected(job: &Job) -> bool {
    job.setup.axes == Axes::Five && job.setup.profile.pair == Pair::HncReview
}

// Undo/redo may change the pair. A WCS step is also a Profile command, but
// only an explicit click on the current profile sends the identical value.
pub(in crate::ui) fn entering(previous: Profile, job: &Job, action: Option<Command>) -> bool {
    selected(job)
        && (previous.pair != job.setup.profile.pair
            || matches!(action, Some(Command::Profile(p)) if p == previous))
}

fn eligible(job: &Job) -> bool {
    selected(job) && !job.assembly_visible()
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Nudge {
    AMinus,
    APlus,
    CMinus,
    CPlus,
    Zero,
}

impl Nudge {
    pub(super) fn next(self, scene: &Scene) -> Option<[f32; 2]> {
        if scene.mode != Mode::Preview || !machine_view(scene.view) {
            return None;
        }
        let [a, c] = scene.review_ac;
        let next = match self {
            Self::AMinus => [a - 15., c],
            Self::APlus => [a + 15., c],
            Self::CMinus => [a, c - 30.],
            Self::CPlus => [a, c + 30.],
            Self::Zero => [0.; 2],
        };
        // Finite exploration window, not machine travel or collision limits.
        (next != scene.review_ac
            && (-60.0..=60.0).contains(&next[0])
            && (-180.0..=180.0).contains(&next[1]))
        .then_some(next)
    }
}

pub(super) fn machine_problem(error: Option<&str>) -> String {
    let Some(reason) = error.map(str::trim).filter(|s| !s.is_empty()) else {
        return "Модель станка не загружена".into();
    };
    let mut chars = reason.chars().map(|c| {
        if c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            ' '
        } else {
            c
        }
    });
    let mut text: String = chars.by_ref().take(72).collect();
    if chars.next().is_some() {
        text.push('…');
    }
    text
}

/// Returns whether the camera needs fitting. Ordinary edits keep the orbit
/// and angles; the plate is a model-space lift, never a work offset.
pub(in crate::ui) fn sync(
    scene: &mut Scene,
    job: &Job,
    loaded: bool,
    enter: bool,
    return_to_model: bool,
) -> bool {
    let active = eligible(job);
    let accessories = job.setup.accessories;
    scene.review_lift = if active && accessories.plate {
        accessories.thickness as f32 // Already validated by Job::apply / Job::restore.
    } else {
        0.
    };
    let ready = active && loaded;
    if return_to_model || !ready {
        scene.review_ac = [0.; 2];
    }
    // Reselecting the active HNC profile must not refit a table already under inspection.
    if enter && ready && !return_to_model && scene.mode == Mode::Preview && machine_view(scene.view)
    {
        return false;
    }
    if enter && ready {
        scene.view = View::Machine;
        scene.mode = Mode::Preview;
    } else if return_to_model || (!ready && machine_view(scene.view)) {
        scene.view = if job.assembly_visible() {
            View::Front
        } else {
            View::Part
        };
        scene.mode = Mode::Model;
    } else {
        return false;
    }
    scene.tool = false;
    scene.path = false;
    true
}

impl Desktop {
    pub(in crate::ui) fn hnc_loaded(&self) -> bool {
        self.active_tab() == Tab::Mill
            && self
                .summary
                .as_ref()
                .is_some_and(|s| s.frames == 0 && s.has_machine && s.machine_error.is_none())
    }

    pub(in crate::ui) fn hnc_ready(&self) -> bool {
        self.hnc_loaded() && self.draft.job.as_ref().is_some_and(eligible)
    }

    pub(in crate::ui) fn restore_review(&mut self) {
        if self.active_tab() == Tab::Mill
            && self.summary.as_ref().is_some_and(|s| s.frames == 0)
            && let Some(job) = self.draft.job.as_ref().filter(|job| selected(job))
        {
            let loaded = self.hnc_loaded();
            self.page = Page::Post;
            self.draft.ribbon_page = Page::Post;
            sync(&mut self.scene, job, loaded, true, false);
        }
    }

    pub(super) fn reopen_review(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Post
            && self.hnc_loaded()
            && let Some(job) = self.draft.job.as_ref().filter(|job| selected(job))
        {
            self.change_profile(job.setup.profile, w, cx);
        }
    }

    pub(super) fn nudge_review(&mut self, nudge: Nudge, cx: &mut Context<Self>) {
        if self.page == Page::Post
            && self.hnc_ready()
            && self.can_navigate(cx)
            && self.error.is_none()
            && let Some(angles) = nudge.next(&self.scene)
        {
            self.scene.review_ac = angles;
            self.submit();
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfaces;

    fn five_axis() -> Job {
        let part = surfaces::recognize(&surfaces::demo().meshes).unwrap();
        let mut job = Job::new(std::sync::Arc::new(part));
        job.apply(Command::Axes(Axes::Five)).unwrap();
        job
    }

    fn enters_after(job: &mut Job, command: Command) -> bool {
        let previous = job.setup.profile;
        job.apply(command).unwrap();
        entering(previous, job, Some(command))
    }

    #[test]
    fn profile_undo_redo_and_axis_change_follow_the_accepted_pair() {
        let mut job = five_axis();
        let mut scene = Scene::default();
        assert!(!eligible(&job));
        let select = Command::Profile(Profile::for_pair(Pair::HncReview));
        assert!(enters_after(&mut job, select));
        assert!(sync(&mut scene, &job, true, true, false));
        assert_eq!((scene.view, scene.mode), (View::Machine, Mode::Preview));
        assert!(!scene.tool && !scene.path);
        scene.review_ac = [15., -30.];
        assert!(!enters_after(&mut job, Command::Undo));
        assert!(sync(&mut scene, &job, true, false, false));
        assert_eq!((scene.view, scene.mode), (View::Part, Mode::Model));
        assert_eq!(scene.review_ac, [0.; 2]);
        assert!(enters_after(&mut job, Command::Redo));
        assert!(sync(&mut scene, &job, true, true, false));
        assert!(!enters_after(&mut job, Command::Axes(Axes::Three)));
        assert!(sync(&mut scene, &job, true, false, false));
        assert_eq!((scene.view, scene.mode), (View::Part, Mode::Model));
    }

    #[test]
    fn plate_and_wcs_edits_keep_table_pose_and_reselection_keeps_wcs() {
        let mut job = five_axis();
        let profile = Profile::for_pair(Pair::HncReview);
        job.apply(Command::Profile(profile)).unwrap();
        let mut scene = Scene {
            view: View::Table,
            mode: Mode::Preview,
            review_ac: [-30., 60.],
            zoom: 2.,
            ..Scene::default()
        };
        let next = profile.step(1).unwrap();
        assert!(!enters_after(&mut job, Command::Profile(next)));
        assert!(!sync(&mut scene, &job, true, false, false));
        let mut fixture = job.setup.accessories;
        fixture.plate = true;
        fixture.thickness = 12.5;
        assert!(!enters_after(&mut job, Command::Accessories(fixture)));
        assert!(!sync(&mut scene, &job, true, false, false));
        assert_eq!(scene.review_lift, 12.5);
        assert_eq!(scene.review_ac, [-30., 60.]);
        assert_eq!((scene.view, scene.zoom), (View::Table, 2.));
        assert!(!enters_after(&mut job, Command::Undo));
        assert!(!sync(&mut scene, &job, true, false, false));
        assert_eq!(scene.review_lift, 0.);
        let table = scene;
        assert!(enters_after(&mut job, Command::Profile(next)));
        assert!(!sync(&mut scene, &job, true, true, false));
        assert_eq!(scene, table);
        scene.view = View::Part;
        scene.mode = Mode::Model;
        assert!(enters_after(&mut job, Command::Profile(next)));
        assert!(sync(&mut scene, &job, true, true, false));
        assert_eq!(job.setup.profile, next);
        assert_eq!(scene.review_ac, [-30., 60.]);
        assert_eq!(scene.view, View::Machine);
    }

    #[test]
    fn missing_meshes_preserve_model_and_assembly_is_never_a_review() {
        let mut job = five_axis();
        job.apply(Command::Profile(Profile::for_pair(Pair::HncReview)))
            .unwrap();
        let mut scene = Scene {
            view: View::Top,
            zoom: 1.5,
            ..Scene::default()
        };
        let original = scene;
        assert!(!sync(&mut scene, &job, false, true, false));
        assert_eq!(scene, original);
        assert!(sync(&mut scene, &job, true, true, false));
        scene.review_ac = [-15., 30.];
        job.show_assembly(true).unwrap();
        assert!(!eligible(&job));
        assert!(sync(&mut scene, &job, true, false, true));
        assert_eq!((scene.view, scene.mode), (View::Front, Mode::Model));
        assert_eq!(scene.review_ac, [0.; 2]);
        job.show_assembly(false).unwrap();
        assert!(sync(&mut scene, &job, true, false, true));
        assert_eq!((scene.view, scene.mode), (View::Part, Mode::Model));
    }

    #[test]
    fn nudges_are_finite_bounded_and_only_for_machine_or_table() {
        let mut scene = Scene::default();
        assert_eq!(Nudge::APlus.next(&scene), None);
        scene.mode = Mode::Preview;
        assert_eq!(Nudge::CMinus.next(&scene), None);
        for view in [View::Machine, View::Table] {
            scene.view = view;
            scene.review_ac = [45., -150.];
            assert_eq!(Nudge::APlus.next(&scene), Some([60., -150.]));
            assert_eq!(Nudge::CMinus.next(&scene), Some([45., -180.]));
            scene.review_ac = [60., -180.];
            assert_eq!(Nudge::APlus.next(&scene), None);
            assert_eq!(Nudge::CMinus.next(&scene), None);
            assert_eq!(Nudge::Zero.next(&scene), Some([0.; 2]));
            scene.review_ac = [-60., 180.];
            assert_eq!(Nudge::AMinus.next(&scene), None);
            assert_eq!(Nudge::CPlus.next(&scene), None);
            scene.review_ac = [f32::INFINITY, f32::NAN];
            assert_eq!(Nudge::AMinus.next(&scene), None);
            assert_eq!(Nudge::CPlus.next(&scene), None);
        }
    }
}
