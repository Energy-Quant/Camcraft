//! Platform-independent geometry and data for a custom window title bar.
//!
//! The native host owns dragging, resizing, and window commands. It passes
//! this contract the laid-out bar and receives the hit regions and action
//! names to use.
//!
//! Provenance: adapted with recorded permission from SolidCraft
//! `crates/ui-kit/src/window_chrome.rs` at
//! `f6c96216790db2919f160f531981975550bf5c6c`, under Apache-2.0
//! (SolidCraft is MIT OR Apache-2.0). SolidCraft records its window-chrome
//! source as VectorCraft `crates/ui-egui/src/titlebar.rs` (MIT OR Apache-2.0).
//! CamCraft keeps only the platform-independent contract and adds checked
//! size conversion helpers; it ports no native frame, glyphs, or app UI.

use egui::{Rect, pos2};

pub mod caption;

/// The application bar's height in logical points.
pub const HEIGHT: f32 = 34.0;

/// One native-style caption button.
pub const BUTTON_WIDTH: f32 = 46.0;

/// Room reserved for Minimize, Maximize/Restore, and Close.
pub const WIDTH: f32 = 3.0 * BUTTON_WIDTH;

/// Room used by the macOS traffic lights when the bar integrates with them.
pub const TRAFFIC_LIGHTS: f32 = 76.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caption {
    Minimize,
    Maximize,
    Close,
}

/// Left-to-right caption order.
pub const CAPTIONS: [Caption; 3] = [Caption::Minimize, Caption::Maximize, Caption::Close];

/// A command for the window host. The UI kit returns one; it does not send
/// viewport commands or close application state itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowAction {
    Minimize,
    Maximize,
    Restore,
    Toggle,
    Close,
}

impl WindowAction {
    pub const ALL: [Self; 5] = [
        Self::Minimize,
        Self::Maximize,
        Self::Restore,
        Self::Toggle,
        Self::Close,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Minimize => "minimize",
            Self::Maximize => "maximize",
            Self::Restore => "restore",
            Self::Toggle => "toggle",
            Self::Close => "close",
        }
    }

    pub fn parse(name: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|action| action.name() == name)
            .ok_or_else(|| {
                format!(
                    "unknown window action `{name}` (minimize, maximize, restore, toggle, close)"
                )
            })
    }
}

/// Which platform-owned regions share the application bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TitleBar {
    /// The host keeps macOS traffic lights over the left end of the bar.
    pub traffic_lights: bool,
    /// The app draws and handles the three caption buttons at the right.
    pub caption_buttons: bool,
    /// The host omits the caption buttons and gives their room to content.
    pub hide_caption_buttons: bool,
}

/// Geometry derived from one title-bar rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleBarLayout {
    /// The empty region the native host may treat as a drag caption.
    pub drag: Option<Rect>,
    /// Space left for the application controls and document tabs.
    pub content: Rect,
    /// The complete caption-button region, flush with the right edge.
    pub captions: Option<Rect>,
}

impl TitleBar {
    #[must_use]
    pub fn shows_caption_buttons(self) -> bool {
        self.caption_buttons && !self.hide_caption_buttons
    }

    /// Partition `bar` without allowing content to enter the reserved caption
    /// area. Very narrow rectangles shrink the content to zero.
    #[must_use]
    pub fn layout(self, bar: Rect) -> TitleBarLayout {
        let caption_left = if self.shows_caption_buttons() {
            (bar.right() - WIDTH).max(bar.left())
        } else {
            bar.right()
        };
        let left = (bar.left()
            + if self.traffic_lights {
                TRAFFIC_LIGHTS
            } else {
                0.0
            })
        .clamp(bar.left(), caption_left);
        TitleBarLayout {
            drag: (self.traffic_lights || self.caption_buttons).then_some(bar),
            content: Rect::from_min_max(pos2(left, bar.top()), pos2(caption_left, bar.bottom())),
            captions: self
                .shows_caption_buttons()
                .then(|| Rect::from_min_max(pos2(caption_left, bar.top()), bar.right_bottom())),
        }
    }
}

/// The physical window size Windows should use after moving between DPIs.
///
/// The logical size stays the same. The result uses the same nearest-integer
/// rounding as winit's physical-size application.
pub fn dpi_scaled_size(size: (i32, i32), old_dpi: u32, new_dpi: u32) -> Option<(i32, i32)> {
    if old_dpi == 0 || new_dpi == 0 || size.0 <= 0 || size.1 <= 0 {
        return None;
    }
    let (old_scale, new_scale) = (f64::from(old_dpi) / 96.0, f64::from(new_dpi) / 96.0);
    let scale = |value: i32| {
        (f64::from(value) / old_scale * new_scale)
            .round()
            .clamp(1.0, f64::from(i32::MAX)) as i32
    };
    Some((scale(size.0), scale(size.1)))
}

#[cfg(test)]
mod tests;
