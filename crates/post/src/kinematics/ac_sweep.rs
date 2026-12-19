//! XYZAC table sweep for the review model, from rigid rotations and the linear interpolation error theorem.
const ERROR_MM: f64 = 0.001;
const MAX_STEPS: usize = 4096;
fn radius(p: [f64; 5], h: f64) -> f64 {
    p[0].hypot(p[1]).hypot(p[2] - h)
}
fn tip([x, y, z, a, c]: [f64; 5], h: f64) -> [f64; 3] {
    let (sa, ca) = (-a).to_radians().sin_cos();
    let (sc, cc) = (-c).to_radians().sin_cos();
    let v = x * sc + y * cc;
    [
        x * cc - y * sc,
        v * ca - (z - h) * sa,
        h + v * sa + (z - h) * ca,
    ]
}
/// Bounds on transformed X/Y/Z for synchronized linear interpolation in XYZAC.
/// Angles are unwrapped tool-positive degrees. The two table axes intersect at (0,0,h).
pub(crate) fn bounds(p: [f64; 5], q: [f64; 5], h: f64) -> Option<[[f64; 3]; 2]> {
    if !h.is_finite()
        || h.abs() > 1e6
        || p.iter().chain(&q).any(|v| !v.is_finite() || v.abs() > 1e6)
    {
        return None;
    }
    let w = ((q[3] - p[3]).abs() + (q[4] - p[4]).abs()).to_radians();
    let d = (q[0] - p[0]).hypot(q[1] - p[1]).hypot(q[2] - p[2]);
    // For R = Rx(-A) Rz(-C), ||R'|| <= w and ||R''|| <= w^2.
    // The radius along the unrotated chord is bounded by the larger end radius.
    let m = w * w * radius(p, h).max(radius(q, h)) + 2.0 * w * d;
    let steps = (m / (8.0 * ERROR_MM)).sqrt().ceil().max(1.0);
    if !steps.is_finite() || steps > MAX_STEPS as f64 {
        return None;
    }
    let n = steps as usize;
    let mut lo = tip(p, h);
    let mut hi = lo;
    for i in 1..=n {
        let t = i as f64 / steps;
        let a = tip(
            if i == n {
                q
            } else {
                std::array::from_fn(|k| p[k] + (q[k] - p[k]) * t)
            },
            h,
        );
        for k in 0..3 {
            lo[k] = lo[k].min(a[k]);
            hi[k] = hi[k].max(a[k]);
        }
    }
    // Chord error on each 1/n interval, plus floating point allowance.
    let pad = if w == 0.0 {
        0.0
    } else {
        m / (8.0 * steps * steps) + 1e-6
    };
    for k in 0..3 {
        lo[k] -= pad;
        hi[k] += pad;
    }
    Some([lo, hi])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn off_midpoint_peak_and_budget() {
        let p = [225., 0., 80., 8., 0.];
        let mut q = p;
        q[4] = -150.;
        let [_, hi] = bounds(p, q, 80.).unwrap();
        let peak = 225. * 8f64.to_radians().cos();
        assert!(hi[1] >= peak && hi[1] - peak < 0.00101);
        q[4] = 1e6;
        assert!(bounds(p, q, 80.).is_none());
        assert!(bounds(p, p, f64::NAN).is_none());
    }
    #[test]
    fn varying_tip_and_both_angles() {
        let p = [20., 10., 15., -57., -70.];
        let q = [-100., 120., 240., 64., 85.];
        let [lo, hi] = bounds(p, q, 80.).unwrap();
        for i in 0..=10000 {
            let t = f64::from(i) / 10000.;
            let point = tip(std::array::from_fn(|k| p[k] + (q[k] - p[k]) * t), 80.);
            for k in 0..3 {
                assert!((lo[k]..=hi[k]).contains(&point[k]));
            }
        }
    }
}
