//! CamCraft Studio glyphs from the bundled PNG silhouettes and GPUI's BGRA format.
use crate::ui::kit;
use gpui::{prelude::*, *};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy)]
#[repr(usize)]
pub(in crate::ui) enum Icon {
    Open,
    Record,
    Cube,
    Machine,
    Fit,
    Tool,
    Path,
    Stock,
    Section,
    Face,
    Rough,
    Finish,
    Table,
    Undo,
    Redo,
    Save,
    Demo,
    Build,
    Laser,
    Cut,
    Fill,
    Browser,
    Inspector,
    Moves,
    Check,
    Turn,
    Post,
    Agent,
    Point,
    Plane,
    Axis,
    New,
    Fixture,
    // Last discriminant sets the size of the fixed decode cache.
    Brand,
}

pub(in crate::ui) fn icon(which: Icon) -> AnyElement {
    sized_icon(which, 18.)
}

pub(in crate::ui) fn sized_icon(which: Icon, size: f32) -> AnyElement {
    // A fixed process-wide cache, shared by every window, including failed decodes.
    const COUNT: usize = Icon::Brand as usize + 1;
    static CACHE: [OnceLock<Result<Arc<RenderImage>, String>>; COUNT] =
        [const { OnceLock::new() }; COUNT];
    let cached = CACHE
        .get(which as usize)
        .map(|slot| slot.get_or_init(|| decode(which)));
    match cached {
        Some(Ok(image)) => img(Arc::clone(image))
            .size(px(size))
            .flex_shrink_0()
            .into_any_element(),
        _ => div()
            .size(px(size))
            .flex_shrink_0()
            .text_color(rgb(kit::WARN))
            .child("◇")
            .into_any_element(),
    }
}

fn decode(which: Icon) -> Result<Arc<RenderImage>, String> {
    macro_rules! png {
        ($name:literal) => {
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/ui/",
                $name,
                ".png"
            ))
            .as_slice()
        };
    }
    let bytes = match which {
        Icon::Open => png!("folder-open"),
        Icon::Record => png!("act-simulate"),
        Icon::Cube => png!("cube"),
        Icon::Machine => png!("tree-machine"),
        Icon::Fit => png!("act-frame-all"),
        Icon::Tool => png!("tool-ball-nose"),
        Icon::Path => png!("act-show-paths"),
        Icon::Table => png!("tree-fixture"),
        Icon::Brand => {
            include_bytes!("../../../../../assets/logo/icons/camcraft-48.png").as_slice()
        }
        Icon::Stock => png!("tree-stock"),
        Icon::Section => png!("op-contour"),
        Icon::Face => png!("op-face"),
        Icon::Rough => png!("op-multiaxis-rough"),
        Icon::Finish => png!("op-flow5d"),
        Icon::Undo => png!("arrow-back-up"),
        Icon::Redo => png!("arrow-forward-up"),
        Icon::Save => png!("device-floppy"),
        Icon::Demo => png!("tree-part"),
        Icon::Build => png!("act-generate"),
        Icon::Laser => png!("op-laser-profile"),
        Icon::Cut => png!("tool-laser"),
        Icon::Fill => png!("op-parallel5d"),
        Icon::Browser => png!("tree-op-group"),
        Icon::Inspector => png!("tree-setup"),
        Icon::Moves => png!("op-trace"),
        Icon::Check => png!("badge-ok"),
        Icon::Turn => png!("tool-turning-insert"),
        Icon::Post => png!("act-post"),
        Icon::Agent => png!("act-report"),
        Icon::Point => png!("op-center-punch"),
        Icon::Plane => png!("op-facing"),
        Icon::Axis => png!("tree-wcs"),
        Icon::New => png!("file-plus"),
        Icon::Fixture => png!("tree-fixture"),
    };
    let mut pixels = ::image::load_from_memory_with_format(bytes, ::image::ImageFormat::Png)
        .map_err(|error| {
            let message = format!("Не удалось загрузить иконку {}: {error}", which as usize);
            eprintln!("{message}");
            message
        })?
        .into_rgba8();
    if matches!(which, Icon::Brand) {
        for pixel in pixels.pixels_mut() {
            pixel.0.swap(0, 2);
        }
    } else {
        // Prefilter the 240 px line art to the same grid as the native 32 px
        // glyphs so narrow strokes survive texture sampling at toolbar size.
        if pixels.width() > 32 {
            pixels = ::image::imageops::thumbnail(&pixels, 32, 32);
        }
        for (x, y, pixel) in pixels.enumerate_pixels_mut() {
            let [b, g, r, _] = tint(which, x, y).to_le_bytes();
            pixel.0 = [b, g, r, pixel.0[3]];
        }
    }
    Ok(Arc::new(RenderImage::new(vec![::image::Frame::new(
        pixels,
    )])))
}

// Accent the feature of each silhouette (path, beam, cutting edge, etc.).
// Coordinates are texels on the bundled 32 × 32 icon grid.
fn tint(which: Icon, x: u32, y: u32) -> u32 {
    const STEEL: u32 = 0x9eb7d5;
    const WHITE: u32 = 0xdbe7f6;
    const SKY: u32 = 0x62b3ff;
    match which {
        Icon::Undo | Icon::Redo => WHITE,
        Icon::Check => kit::OK,
        Icon::Open if x < 14 && y >= 19 => SKY,
        Icon::Save if (9..23).contains(&x) && y < 12 => SKY,
        Icon::New if y > 12 && x > 10 => SKY,
        Icon::Open | Icon::Save | Icon::New => WHITE,
        Icon::Record if x > 7 => SKY,
        Icon::Cube if y <= 16_u32.saturating_sub(x.abs_diff(16) / 2) => SKY,
        Icon::Stock | Icon::Demo if y < 10 => SKY,
        Icon::Machine if (12..22).contains(&x) && (10..23).contains(&y) => WHITE,
        Icon::Fit | Icon::Path if (9..23).contains(&x) && (9..23).contains(&y) => SKY,
        Icon::Tool if y >= 13 => SKY,
        Icon::Section | Icon::Face if (6..26).contains(&x) && (6..26).contains(&y) => SKY,
        Icon::Rough | Icon::Finish if y < 14 => SKY,
        Icon::Table if (10..18).contains(&x) => WHITE,
        Icon::Build if x > 19 => WHITE,
        Icon::Build | Icon::Moves => SKY,
        Icon::Laser | Icon::Cut if (11..26).contains(&y) => SKY,
        Icon::Fill if y > 18 && (6..22).contains(&x) => SKY,
        Icon::Browser if y > 13 && (8..25).contains(&x) => SKY,
        Icon::Inspector if y < 7 => SKY,
        Icon::Turn | Icon::Fixture | Icon::Plane if y < 15 => SKY,
        Icon::Point | Icon::Axis if x <= 14 => SKY,
        Icon::Agent | Icon::Post if y > 11 && (7..25).contains(&x) => SKY,
        _ => STEEL,
    }
}
