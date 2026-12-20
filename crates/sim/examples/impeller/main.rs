//! Offline impeller material account. Voxel centres and implicit cutter as in
//! Yau, Tsou & Tong, Adaptive NC Simulation for Multi-axis Solid Machining (2005).
//! A display experiment: not a replacement for the stock or collision verdict.
use camcraft_sim::cl::angles_to_axis;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

mod target;
#[cfg(test)]
mod tests;

type Pose = [f64; 5];
type Fallible<T> = Result<T, Box<dyn Error>>;
const R: f64 = 3.0;
const FLUTE: f64 = 22.0;
const KEEP: u16 = u16::MAX;
const LOW: [f64; 3] = [-90., -90., 14.];

struct Stock {
    n: usize,
    nz: usize,
    pitch: f64,
    first_cut: Vec<u16>,
    nominal: Vec<u8>,
}

impl Stock {
    // The bore is deliberately not pre-drilled. Uncut core remains visible.
    fn new(pitch: f64) -> Self {
        let n = (180. / pitch).round() as usize;
        let nz = (66. / pitch).round() as usize;
        let mut s = Self {
            n,
            nz,
            pitch,
            first_cut: vec![0; n * n * nz],
            nominal: vec![0; n * n * nz],
        };
        for j in 0..n {
            for i in 0..n {
                let x = s.pos(i, 0);
                let y = s.pos(j, 1);
                let r = x.hypot(y);
                if r > 90. {
                    continue;
                }
                let column = target::Column::at(r, y.atan2(x));
                for k in 0..nz {
                    let idx = (k * n + j) * n + i;
                    s.first_cut[idx] = KEEP;
                    s.nominal[idx] = u8::from(column.contains(s.pos(k, 2)));
                }
            }
        }
        s
    }

    fn pos(&self, i: usize, dim: usize) -> f64 {
        LOW[dim] + (i as f64 + 0.5) * self.pitch
    }

    fn range(&self, lo: f64, hi: f64, dim: usize) -> std::ops::Range<usize> {
        let count = if dim == 2 { self.nz } else { self.n };
        let a = ((lo - LOW[dim]) / self.pitch).floor() as usize;
        let b = ((hi - LOW[dim]) / self.pitch).ceil() as usize;
        a.min(count)..b.min(count)
    }

    fn stamp(&mut self, p: Pose, frame: u16) -> Fallible<()> {
        let [x, y, z, a, c] = p;
        let [u, v, w] = angles_to_axis([a, 0., c]).ok_or("undefined tilt")?;
        if w < 0.7 {
            return Err("outside fixture tilt domain".into());
        }
        // At a horizontal slice the bounding ellipse has major radius R / w.
        let pad = R / w;
        for k in self.range(z, z + FLUTE * w + R, 2) {
            let dz = self.pos(k, 2) - z;
            let cx = x + dz * u / w;
            let cy = y + dz * v / w;
            let ii = self.range(cx - pad, cx + pad, 0);
            for j in self.range(cy - pad, cy + pad, 1) {
                let dy = self.pos(j, 1) - y;
                let row = (k * self.n + j) * self.n;
                for i in ii.clone() {
                    let h = row + i;
                    if self.first_cut[h] != KEEP {
                        continue;
                    }
                    let dx = self.pos(i, 0) - x;
                    let t = dx * u + dy * v + dz * w;
                    if t > FLUTE {
                        continue;
                    }
                    let rr = dx * dx + dy * dy + dz * dz - t * t;
                    if rr + (R - t).max(0.).powi(2) <= R * R {
                        self.first_cut[h] = frame;
                    }
                }
            }
        }
        Ok(())
    }

    fn sweep(&mut self, from: Pose, to: Pose, frame: u16) -> Fallible<()> {
        // Bound travel of every cutter point, including flank motion from A/C.
        let d: Pose = std::array::from_fn(|i| to[i] - from[i]);
        let length =
            d[0].hypot(d[1]).hypot(d[2]) + FLUTE.hypot(R) * (d[3].abs() + d[4].abs()).to_radians();
        if !length.is_finite() || length > 500. || d[3].abs().max(d[4].abs()) >= 180. {
            return Err(format!("unresolved movement {frame}").into());
        }
        let n = (length / (self.pitch * 0.4)).ceil().max(1.) as usize;
        for j in 1..=n {
            let f = j as f64 / n as f64;
            self.stamp(std::array::from_fn(|i| from[i] + f * d[i]), frame)?;
        }
        Ok(())
    }
}

fn simulate(poses: &[Pose], pitch: f64) -> Fallible<Stock> {
    if !(2..KEEP as usize).contains(&poses.len())
        || poses.iter().any(|p| {
            !p.iter().all(|x| x.is_finite() && x.abs() < 1000.) || p[3].abs() > 45. || p[2] < LOW[2]
        })
        || poses[0][2] < 90.
        || poses[poses.len() - 1][2] < 90.
    {
        return Err("invalid offline fixture path".into());
    }
    let mut stock = Stock::new(pitch);
    for (i, pair) in poses.windows(2).enumerate() {
        stock.sweep(pair[0], pair[1], (i + 1) as u16)?;
    }
    Ok(stock)
}

fn main() -> Fallible<()> {
    let dir = std::env::args_os()
        .nth(1)
        .ok_or("expected a capture directory")?;
    let dir = Path::new(&dir);
    let pitch = match std::env::args().nth(2).as_deref() {
        Some("0.5") => 0.5,
        None | Some("0.75") => 0.75,
        _ => return Err("choose 0.5 or 0.75 mm voxels".into()),
    };
    let poses: Vec<Pose> = serde_json::from_slice(&fs::read(dir.join("posted.json"))?)?;
    let s = simulate(&poses, pitch)?;
    let mut removed = vec![0usize; poses.len()];
    let mut gouge = vec![0usize; poses.len()];
    let mut rest = 0;
    let mut stock = 0;
    let mut binary = Vec::with_capacity(3 * s.first_cut.len());
    for (&t, &goal) in s.first_cut.iter().zip(&s.nominal) {
        binary.extend(t.to_le_bytes());
        if t != 0 {
            stock += 1;
            if t != KEEP {
                removed[t as usize] += 1;
                gouge[t as usize] += goal as usize;
            } else if goal == 0 {
                rest += 1;
            }
        }
    }
    binary.extend(&s.nominal);
    let report = serde_json::json!({
        "pitch":pitch,"dims":[s.n,s.n,s.nz],"low":LOW,"stock":stock,
        "removed":removed,"gouge":gouge,"rest":rest,"flute":FLUTE,"radius":R
    });
    let path = dir.join(format!("grid-{pitch}"));
    fs::create_dir(&path)?;
    for (name, bytes) in [
        ("field.bin", binary),
        ("report.json", serde_json::to_vec(&report)?),
    ] {
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path.join(name))?
            .write_all(&bytes)?;
    }
    println!(
        "{stock} voxels, {} removed, {} inside nominal, {rest} extra",
        removed.iter().sum::<usize>(),
        gouge.iter().sum::<usize>()
    );
    Ok(())
}
