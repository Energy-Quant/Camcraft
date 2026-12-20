//! Analytical meridian of a stepped shaft, from circle tangency and standard OD turning practice.
use super::{Cycle, Setup};

const MAX_PASSES: usize = 128;

/// X is a diameter even on the paths of the nose centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xz {
    pub x: f64,
    pub z: f64,
}

impl Xz {
    fn distance(self, to: Self) -> f64 {
        ((to.x - self.x) * 0.5).hypot(to.z - self.z)
    }
}

/// Independent open strokes. The radial exit from an OD pass may still be
/// cutting the shoulder, so it belongs to the feed, never to the rapid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pass {
    pub cycle: Cycle,
    pub feed: [Xz; 3],
}

impl Pass {
    pub fn rapids(self, home: Xz) -> [[Xz; 2]; 2] {
        let [start, _, end] = self.feed;
        [[home, start], [end, home]]
    }
}

#[derive(Debug)]
pub struct Plan {
    /// Nominal upper profile, not the result of stock removal.
    pub profile: Vec<Xz>,
    pub home: Xz,
    pub passes: Vec<Pass>,
    pub feed_mm: f64,
    pub feed_seconds: f64,
}

impl Plan {
    pub(super) fn build(s: Setup) -> Result<Self, String> {
        s.validate()?;
        let margin = s.nose_radius + s.clearance;
        let mut plan = Self {
            profile: profile(s),
            home: Xz {
                x: s.stock_diameter + 2. * margin,
                z: s.face_stock + margin,
            },
            passes: Vec::new(),
            feed_mm: 0.,
            feed_seconds: 0.,
        };
        // The face is fed down to the axis. Its axial exit is in the
        // freshly faced space. Both rapids stay outside the raw blank.
        if matches!(s.cycle, Cycle::All | Cycle::Face) {
            let mut left = s.face_stock;
            while left > 0. {
                left = next_level(left, 0., s.depth);
                let z = left + s.nose_radius;
                let feed = [
                    Xz { x: plan.home.x, z },
                    Xz { x: 0., z },
                    Xz {
                        x: 0.,
                        z: plan.home.z,
                    },
                ];
                plan.push(
                    s,
                    Pass {
                        cycle: Cycle::Face,
                        feed,
                    },
                )?;
            }
        }
        // First turn the full span, then shorten the passes to the neck.
        // The finish allowance applies to the shoulder as well as the OD.
        if matches!(s.cycle, Cycle::All | Cycle::Rough) {
            let mut radius = s.stock_diameter / 2.;
            for (diameter, length) in steps(s) {
                let target = diameter / 2. + s.leave;
                while radius > target {
                    radius = next_level(radius, target, s.depth);
                    plan.od(s, Cycle::Rough, radius, -length + s.leave)?;
                }
            }
        }
        if matches!(s.cycle, Cycle::All | Cycle::Finish) {
            for (diameter, length) in steps(s) {
                plan.od(s, Cycle::Finish, diameter / 2., -length)?;
            }
        }
        Ok(plan)
    }

    fn od(&mut self, s: Setup, cycle: Cycle, radius: f64, stop: f64) -> Result<(), String> {
        // The same disc is tangent to the cylinder and the shoulder at
        // the change of feed direction. Its inside corner leaves a fillet.
        let x = 2. * (radius + s.nose_radius);
        let z = stop + s.nose_radius;
        let feed = [
            Xz { x, z: self.home.z },
            Xz { x, z },
            Xz { x: self.home.x, z },
        ];
        self.push(s, Pass { cycle, feed })
    }

    fn push(&mut self, s: Setup, pass: Pass) -> Result<(), String> {
        if self.passes.len() >= MAX_PASSES {
            return Err(format!(
                "Больше {MAX_PASSES} проходов. Увеличьте ap или уменьшите съём."
            ));
        }
        if pass.feed.iter().any(|p| {
            !(0.0..=self.home.x).contains(&p.x)
                || !p.z.is_finite()
                || p.z > self.home.z
                || p.z - s.nose_radius <= s.jaw_z() + s.clearance
        }) {
            return Err("Проход выходит из области эскиза или задевает зону зажима.".into());
        }
        let [a, b, c] = pass.feed;
        let length = a.distance(b) + b.distance(c);
        let feed = if pass.cycle == Cycle::Finish {
            s.finish_feed
        } else {
            s.rough_feed
        };
        self.feed_mm += length;
        self.feed_seconds += 60. * length / (feed * s.rpm);
        self.passes.push(pass);
        Ok(())
    }

    pub fn count(&self, cycle: Cycle) -> usize {
        self.passes
            .iter()
            .filter(|p| cycle == Cycle::All || p.cycle == cycle)
            .count()
    }

    /// The union of the out-and-back rapid strokes, only for drawing.
    /// Overpainting coincident dashes would turn them into solid lines.
    pub fn rapid_lines(&self) -> [[Xz; 2]; 2] {
        let (mut radial, mut axial) = (self.home, self.home);
        for pass in &self.passes {
            for [a, b] in pass.rapids(self.home) {
                radial.x = radial.x.min(a.x).min(b.x);
                axial.z = axial.z.min(a.z).min(b.z);
            }
        }
        [[self.home, radial], [self.home, axial]]
    }
}

fn steps(s: Setup) -> [(f64, f64); 2] {
    [
        (s.body_diameter, s.length),
        (s.neck_diameter, s.neck_length),
    ]
}

// Land exactly on the target; don't add a pass for roundoff at a multiple of ap.
fn next_level(current: f64, target: f64, depth: f64) -> f64 {
    let next = current - depth;
    if next - target <= 1e-10 { target } else { next }
}

fn profile(s: Setup) -> Vec<Xz> {
    let mut points = vec![
        Xz {
            x: s.stock_diameter,
            z: s.stock_start(),
        },
        Xz {
            x: s.stock_diameter,
            z: -s.length,
        },
    ];
    // Only the displayed root fillets are chorded; the cuts use the
    // analytic tangent points and do not read this polyline back.
    for ((diameter, length), z) in steps(s).into_iter().zip([-s.neck_length, 0.]) {
        for i in 0..=24 {
            let a = std::f64::consts::FRAC_PI_2 * f64::from(i) / 24.;
            points.push(Xz {
                x: diameter + 2. * s.nose_radius * (1. - a.sin()),
                z: -length + s.nose_radius * (1. - a.cos()),
            });
        }
        points.push(Xz { x: diameter, z });
    }
    points.push(Xz { x: 0., z: 0. });
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_section_has_two_tangent_fillets_with_the_selected_radius() {
        let s = Setup {
            nose_radius: 1.2,
            ..Setup::default()
        };
        let plan = Plan::build(s).unwrap();
        assert!(
            plan.profile
                .windows(2)
                .all(|q| q[0].z <= q[1].z && q[0].x >= q[1].x)
        );
        for (diameter, length) in steps(s) {
            let center = Xz {
                x: diameter + 2. * s.nose_radius,
                z: -length + s.nose_radius,
            };
            let mut arc = plan.profile.iter().filter(|p| {
                p.z >= -length && p.z <= center.z && p.x >= diameter && p.x <= center.x
            });
            assert!(arc.clone().count() > 2);
            assert!(arc.all(|&p| (p.distance(center) - s.nose_radius).abs() < 1e-9));
        }
    }

    #[test]
    fn collapsed_display_rails_cover_every_actual_rapid_without_crossing_stock() {
        for cycle in [Cycle::All, Cycle::Face, Cycle::Rough, Cycle::Finish] {
            let s = Setup {
                cycle,
                ..Setup::default()
            };
            let plan = Plan::build(s).unwrap();
            let rails = plan.rapid_lines();
            for [a, b] in plan.passes.iter().flat_map(|p| p.rapids(plan.home)) {
                assert!(rails.iter().any(|[p, q]| {
                    (a.z == p.z && b.z == q.z && p.z == q.z && a.x.min(b.x) >= q.x)
                        || (a.x == p.x && b.x == q.x && p.x == q.x && a.z.min(b.z) >= q.z)
                }));
            }
        }
    }
}
