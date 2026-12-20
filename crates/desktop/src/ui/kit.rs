//! Shared GPUI chrome from the CamCraft Studio layout brief and public CAD UI references.
use gpui::{prelude::*, *};

pub(in crate::ui) use super::chrome::icons::{Icon, icon, sized_icon};

pub(in crate::ui) const FONT: &str = "Noto Sans";
pub(in crate::ui) const BG: u32 = 0x1c2028;
pub(in crate::ui) const FIELD: u32 = 0x303642;
pub(in crate::ui) const PANEL: u32 = 0x262b35;
pub(in crate::ui) const HEAD: u32 = 0x232832;
pub(in crate::ui) const LINE: u32 = 0x404754;
pub(in crate::ui) const INPUT: u32 = 0x1b2029;
pub(in crate::ui) const RAISED: u32 = 0x333a47;
pub(in crate::ui) const TEXT: u32 = 0xe9eef6;
pub(in crate::ui) const MUTED: u32 = 0xafbacb;
pub(in crate::ui) const BLUE: u32 = 0x579fff;
pub(in crate::ui) const SOFT: u32 = 0xadd2ff;
pub(in crate::ui) const SELECTED: u32 = 0x2a486d;
pub(in crate::ui) const HOVER: u32 = 0x354963;
pub(in crate::ui) const PRIMARY: u32 = 0x2468bc;
pub(in crate::ui) const OK: u32 = 0x78d1ae;
pub(in crate::ui) const WARN: u32 = 0xffc074;
pub(in crate::ui) const BAD: u32 = 0xff938a;
pub(in crate::ui) const RIBBON_HEIGHT: f32 = 86.;

pub(in crate::ui) fn row() -> Div {
    div().flex().items_center()
}

pub(in crate::ui) fn col() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}

pub(in crate::ui) fn small(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(rgb(MUTED))
        .child(text.into())
}

pub(in crate::ui) fn strong(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .line_height(px(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT))
        .child(text.into())
}

pub(in crate::ui) fn rule() -> Div {
    div().w_full().h(px(1.)).flex_shrink_0().bg(rgb(LINE))
}

pub(in crate::ui) fn panel_widths(compact: bool) -> (f32, f32) {
    if compact { (208., 280.) } else { (252., 314.) }
}

pub(in crate::ui) fn panel(width: f32) -> Div {
    col()
        .w(px(width))
        .flex_shrink_0()
        .rounded(px(7.))
        .border_1()
        .border_color(rgb(LINE))
        .bg(rgb(PANEL))
        .overflow_hidden()
}

pub(in crate::ui) fn cap(title: impl Into<SharedString>, glyph: Icon) -> Div {
    row()
        .h(px(36.))
        .flex_shrink_0()
        .px(px(12.))
        .gap(px(8.))
        .bg(rgb(HEAD))
        .border_b_1()
        .border_color(rgb(LINE))
        .child(sized_icon(glyph, 17.))
        .child(strong(title).min_w_0().truncate())
        .child(div().flex_1())
}

pub(in crate::ui) fn section(text: impl Into<SharedString>) -> Div {
    row()
        .h(px(28.))
        .flex_shrink_0()
        .px(px(10.))
        .child(small(text).font_weight(FontWeight::SEMIBOLD).truncate())
}

pub(in crate::ui) fn ribbon() -> Div {
    row()
        .h(px(RIBBON_HEIGHT))
        .min_w_0()
        .flex_shrink_0()
        .border_b_1()
        .border_color(rgb(LINE))
        .bg(rgb(PANEL))
        .whitespace_nowrap()
        .overflow_hidden()
}

pub(in crate::ui) fn group(label: &'static str, items: Div) -> Div {
    // Two 28 px fields or a single icon row share one caption baseline.
    col()
        .flex_shrink_0()
        .items_center()
        .px(px(6.))
        .gap(px(2.))
        .border_r_1()
        .border_color(rgb(LINE))
        .child(row().h(px(60.)).flex_shrink_0().child(items))
        .child(small(label).text_size(px(11.5)))
}

pub(in crate::ui) fn tiles() -> Div {
    row().flex_shrink_0().gap(px(3.))
}

// Keep the caller's focus, accessibility, disabled styling and pointer handlers.
pub(in crate::ui) fn tile(
    base: Stateful<Div>,
    glyph: Icon,
    label: &'static str,
    width: f32,
    active: bool,
) -> Stateful<Div> {
    base.flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .w(px(width))
        .h(px(58.))
        .p_0()
        .gap(px(4.))
        .rounded(px(5.))
        .border_1()
        .border_color(transparent_black())
        .bg(transparent_black())
        .when(active, |tile| {
            if matches!(glyph, Icon::Browser | Icon::Inspector) {
                tile.bg(rgb(RAISED)).text_color(rgb(SOFT))
            } else {
                tile.bg(rgb(SELECTED)).border_color(rgb(BLUE))
            }
        })
        .text_size(px(12.))
        .line_height(px(16.))
        .whitespace_nowrap()
        .child(sized_icon(glyph, 22.))
        .child(div().child(label))
}

pub(in crate::ui) fn dock() -> Div {
    row()
        .h(px(36.))
        .flex_shrink_0()
        .justify_center()
        .gap(px(3.))
        .px(px(5.))
        .rounded(px(7.))
        .border_1()
        .border_color(rgb(LINE))
        .bg(rgb(HEAD))
        .whitespace_nowrap()
}

pub(in crate::ui) fn status() -> Div {
    row()
        .h(px(40.))
        .flex_shrink_0()
        .mx(px(8.))
        .mb(px(8.))
        .px(px(12.))
        .gap(px(8.))
        .rounded(px(7.))
        .border_1()
        .border_color(rgb(LINE))
        .bg(rgb(HEAD))
        .flex_nowrap()
        .whitespace_nowrap()
        .overflow_hidden()
}
