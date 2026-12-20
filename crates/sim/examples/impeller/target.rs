//! Independent membership test of the original synthetic nine-blade wheel.
//! Used for comparison only; the cutter never reads these labels.
use std::f64::consts::TAU;

pub struct Column {
    pub r: f64,
    phase: f64,
    hub: f64,
    height: f64,
    lean: f64,
    half: f64,
    bottom: f64,
}

impl Column {
    pub fn at(r: f64, t: f64) -> Self {
        let u = ((r - 25.) / 63.).clamp(0., 1.);
        let hub = match r {
            x if x < 8. => 0.,
            x if x < 9. => 69. + x - 8.,
            x if x < 13. => 70.,
            x if x < 14. => 83. - x,
            x if x < 16. => 69. - 3.5 * (x - 14.),
            x if x < 19. => 62. - 8. * (x - 16.) / 3.,
            x if x < 22. => 54. - 2. * (x - 19.),
            x if x < 25. => 48. - 4. * (x - 22.) / 3.,
            x if x > 89. => 22. - (x - 89.),
            _ => 22. + 22. * (1. - u).powi(3),
        };
        Self {
            r,
            hub,
            phase: t + (22. * u + 43. * u * u).to_radians(),
            height: 12. + 22. * (1. - u).powi(2),
            lean: (16. - 10. * u).to_radians(),
            half: (2.1 - 0.8 * u) / r.max(1.),
            bottom: 14. + (r - 89.).max(0.),
        }
    }

    pub fn contains(&self, z: f64) -> bool {
        if z <= self.hub {
            return z >= self.bottom;
        }
        if !(25.0..=88.0).contains(&self.r) {
            return false;
        }
        let v = (z - self.hub) / self.height;
        let period = TAU / 9.;
        let d = (self.phase + self.lean * v + period / 2.).rem_euclid(period) - period / 2.;
        v <= 1. && d.abs() <= self.half * (1. - 0.3 * v)
    }
}
