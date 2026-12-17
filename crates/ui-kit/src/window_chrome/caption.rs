//! Physical-pixel caption geometry published by the UI to a native host.
//!
//! The rectangle rule is half-open: the minimum edge is included and the
//! maximum edge is excluded.
//!
//! Provenance: adapted with recorded permission from SolidCraft
//! `crates/ui-kit/src/window_chrome/caption.rs` at
//! `f6c96216790db2919f160f531981975550bf5c6c`, under Apache-2.0
//! (SolidCraft is MIT OR Apache-2.0). CamCraft removes SolidCraft's window
//! registry and platform hooks, and adds checked point/pixel conversions.

use egui::{Pos2, Rect};

/// A rectangle in client-area physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PxRect {
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
}

impl PxRect {
    #[must_use]
    pub const fn new(min_x: i32, min_y: i32, max_x: i32, max_y: i32) -> Self {
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    #[must_use]
    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.min_x && x < self.max_x && y >= self.min_y && y < self.max_y
    }

    /// Convert an egui rectangle to physical pixels, rounding its minimum
    /// outward down and its maximum outward up.
    pub fn from_points(rect: Rect, pixels_per_point: f32) -> Option<Self> {
        if !positive_scale(pixels_per_point) || !rect.is_finite() || !rect.is_positive() {
            return None;
        }
        Some(Self {
            min_x: to_pixel(rect.left(), pixels_per_point, true)?,
            min_y: to_pixel(rect.top(), pixels_per_point, true)?,
            max_x: to_pixel(rect.right(), pixels_per_point, false)?,
            max_y: to_pixel(rect.bottom(), pixels_per_point, false)?,
        })
    }

    /// Convert this physical-pixel rectangle back to egui points.
    pub fn to_points(self, pixels_per_point: f32) -> Option<Rect> {
        if !positive_scale(pixels_per_point) {
            return None;
        }
        let scale = f64::from(pixels_per_point);
        let point = |pixel: i32| {
            let value = f64::from(pixel) / scale;
            (value >= f64::from(f32::MIN) && value <= f64::from(f32::MAX)).then_some(value as f32)
        };
        Some(Rect::from_min_max(
            Pos2::new(point(self.min_x)?, point(self.min_y)?),
            Pos2::new(point(self.max_x)?, point(self.max_y)?),
        ))
    }
}

/// Convert a native physical-pixel pointer point to egui logical points.
pub fn physical_point_to_points(x: i32, y: i32, pixels_per_point: f32) -> Option<Pos2> {
    let rect = PxRect::new(x, y, x, y).to_points(pixels_per_point)?;
    Some(rect.min)
}

/// What the title bar contains at a client pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionHit {
    Drag,
    Client,
    MaximizeButton,
    Outside,
}

/// The caption regions from the last UI pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaptionLayout {
    pub bar: PxRect,
    pub interactive: Vec<PxRect>,
    pub maximize: Option<PxRect>,
}

impl CaptionLayout {
    /// Resolve a caption hit by priority: outside, interactive control,
    /// maximize button, then bare drag space.
    #[must_use]
    pub fn hit(&self, x: i32, y: i32) -> CaptionHit {
        if !self.bar.contains(x, y) {
            CaptionHit::Outside
        } else if self.interactive.iter().any(|rect| rect.contains(x, y)) {
            CaptionHit::Client
        } else if self.maximize.is_some_and(|rect| rect.contains(x, y)) {
            CaptionHit::MaximizeButton
        } else {
            CaptionHit::Drag
        }
    }
}

fn positive_scale(value: f32) -> bool {
    value.is_finite() && value > 0.0
}

fn to_pixel(point: f32, pixels_per_point: f32, round_down: bool) -> Option<i32> {
    let scaled = f64::from(point) * f64::from(pixels_per_point);
    let rounded = if round_down {
        scaled.floor()
    } else {
        scaled.ceil()
    };
    (rounded >= f64::from(i32::MIN) && rounded <= f64::from(i32::MAX)).then_some(rounded as i32)
}

#[cfg(test)]
mod tests;
