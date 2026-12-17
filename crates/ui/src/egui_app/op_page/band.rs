//! The status band of the plan-B operation page (#5502): the kit's notice
//! band in the tone's fill (#5962 slice 6), the state glyph and ONE state
//! word, a running generation's busy word in front of it, and ONE sub line
//! of facts that wraps and is never cut. The word and the facts come from the one
//! `OperationState`; the tone and the detail list from the legacy
//! `status_text`, so the band, the pills, the Browser row and the Issues
//! card cannot disagree.
//!
//! Provenance: our own code over SolidCraft's public kit `banner` (MIT OR
//! Apache-2.0 at the pinned rev; decision 655); no HSMWorks material involved.

use camcraft_ui_kit::contrast;
use egui::{Color32, Label, RichText, ScrollArea, Sense, Ui, Vec2};

use camcraft_app::model;

use crate::operation_state::{OperationState, Word};
use crate::state::State;

use super::super::colorvision::text_inks;
use super::super::layout::Tone;
use super::super::theme::Tokens;

/// What the band shows (pure; the tests read it).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Band {
    pub word: &'static str,
    pub state: Word,
    pub sub: String,
    pub tone: Tone,
    pub details: Vec<String>,
    pub busy: Option<String>,
    /// #6108: a current op's estimated time ("est 0:48"), drawn after the
    /// state word; `None` (no time, not 0) for any other state.
    pub est: Option<String>,
}

/// The band of operation `target` from its state `os` and the legacy
/// status (`status_text`: its tone and its detail list).
#[must_use]
pub(crate) fn band(state: &State, target: &str, os: &OperationState, tone: Tone, details: Vec<String>) -> Band {
    let moves = os.moves;
    let count = os.warning_count_text();
    let tail = if count.is_empty() { String::new() } else { format!(" \u{b7} {count}") };
    let sub = match os.word {
        Word::Never => "No toolpath yet. Generate computes it.".to_owned(),
        Word::UpToDate => format!("{moves} moves"),
        Word::Review if count.is_empty() => format!("{moves} moves \u{b7} entry notes to review"),
        Word::Review => format!("{moves} moves \u{b7} {count}"),
        // #6185 (owner, #6176): the Stale band is the word alone; the facts
        // and the reason are in the Issues card, once.
        Word::Stale => String::new(),
        // #6006: a refusal's reason is in the Issues card, once; the page
        // keeps the word and the link.
        // The word and the link are one short row: a long one pushes the page wide.
        Word::PostRefused | Word::Blocked => "See Issues".to_owned(),
        Word::Incomplete => format!("{moves} moves \u{b7} {}{tail}", os.incomplete_line().unwrap_or_default()),
        Word::Failed => {
            // #5887: the reason is in the Issues card, once.
            if moves > 0 { format!("See Issues \u{b7} {moves} moves from an earlier run, not current") } else { "See Issues".to_owned() }
        }
    };
    let stale = os.word == Word::Stale;
    let details = if stale { Vec::new() } else { details };
    let word = if stale { "Stale" } else { os.headline() };
    let est = model::find_by_name(&state.world, target).and_then(|e| crate::operation_state::estimate_text(&state.world, &e, os.word));
    Band { word, state: os.word, sub, tone, details, busy: state.generation_word(target), est }
}

/// The kit tone of a status tone: Ok reads as success, Quiet as neutral.
fn kit_tone(tone: Tone) -> solidcraft_ui_kit::AssistantTone {
    use solidcraft_ui_kit::AssistantTone as K;
    match tone {
        Tone::Ok => K::Success,
        Tone::Warn => K::Warning,
        Tone::Error => K::Error,
        Tone::Quiet => K::Neutral,
    }
}

/// The fill that the kit notice band paints for a tone (its own tone fills;
/// the Warning fill is translucent). A test pins that the band paints it.
fn tone_fill(t: &solidcraft_theme::Tokens, tone: Tone) -> Color32 {
    match tone {
        Tone::Ok => t.form_success_fill,
        Tone::Warn => t.warning.gamma_multiply(0.12),
        Tone::Error => t.form_error_fill,
        Tone::Quiet => t.dialog_footer,
    }
}

/// The first of `candidates` that reads on `fill` at the body floor, else
/// the more readable of white and black (`contrast::on_fill`): so no theme
/// leaves the word or the glyph below the floor.
fn readable_on(fill: Color32, candidates: &[Color32]) -> Color32 {
    candidates.iter().copied().find(|c| contrast::ratio(*c, fill) >= contrast::BODY).unwrap_or_else(|| contrast::on_fill(fill))
}

/// The inks of the band on the tone's drawn fill.
pub(crate) struct BandInks {
    /// The state word and the glyph.
    pub word: Color32,
    /// The sub line, the estimate, the link and the Details toggle.
    pub body: Color32,
    /// The busy word of a running generation.
    pub busy: Color32,
}

/// The inks of the band's word and glyph, its body text and its busy word
/// on the tone's drawn fill. The word takes the colour-vision ink first,
/// then the kit tone's own text colour; the body takes the page text first;
/// the busy word takes the accent first; each ends at the kit's text colour.
pub(crate) fn band_inks(t: &solidcraft_theme::Tokens, tone: Tone, ground: Color32, vision_ink: Color32, page_text: Color32, accent: Color32) -> BandInks {
    let fill = solidcraft_theme::composite(tone_fill(t, tone), ground);
    let kit_ink = match tone {
        Tone::Ok => t.form_success,
        Tone::Warn => t.warning,
        Tone::Error => t.form_error,
        Tone::Quiet => t.form_dim,
    };
    BandInks {
        word: readable_on(fill, &[vision_ink, kit_ink, t.form_ink]),
        body: readable_on(fill, &[page_text, t.form_ink]),
        busy: readable_on(fill, &[accent, t.form_ink]),
    }
}

/// Draw the band. `key` holds the Details open flag (view state);
/// `sub_max` caps the sub line's own scroll, so a long reason never
/// pushes the action band off the card. Returns whether the details are
/// open, and whether the failed band's "See Issues" link was clicked.
pub(super) fn draw(ui: &mut Ui, state: &State, pal: &Tokens, b: &Band, key: egui::Id, sub_max: f32) -> (bool, bool) {
    let inks = text_inks(ui, &state.session_prefs);
    let vision_ink = match b.tone {
        Tone::Ok => pal.accent,
        Tone::Warn => inks.warn,
        Tone::Error => inks.error,
        Tone::Quiet => pal.text_dim,
    };
    let page_text = if matches!(b.tone, Tone::Warn | Tone::Error) { pal.text } else { pal.text_dim };
    // The inks read on the fill that the kit band draws (4.5:1), not on the page.
    // The Properties card is the kit's panel host frame, filled with the kit's toolbar colour
    // (translucent in some themes: over the window ground).
    let kit = solidcraft_theme::Tokens::get();
    let ground = solidcraft_theme::composite(kit.toolbar, pal.viewport);
    let BandInks { word: ink, body, busy: busy_ink } = band_inks(&kit, b.tone, ground, vision_ink, page_text, pal.accent);
    let mut open: bool = ui.ctx().data(|d| d.get_temp(key)).unwrap_or(false);
    // #5889: a failed run is one line, its word and a link to the Issues
    // card that holds the reason (#5887), so Generate stays on a short card.
    let failed = matches!(b.state, Word::Failed | Word::Blocked | Word::PostRefused);
    let mut see_issues = false;
    // #5962 slice 6: the kit's notice band draws the fill, border and margins; the tone picks its fill.
    solidcraft_ui_kit::banner(ui, kit_tone(b.tone), |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            if let Some(set) = super::super::icons::IconSet::from_ctx(ui.ctx())
                && let Some(tex) = set.texture(super::super::tree_state::row_state_glyph(b.state))
            {
                let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0));
                ui.painter().image(tex.id(), rect, uv, ink);
            }
            if let Some(busy) = &b.busy {
                ui.label(RichText::new(busy).color(busy_ink).strong());
            }
            ui.label(RichText::new(b.word).color(ink).strong());
            // #6108: the word row has room; the sub line keeps its length.
            if let Some(est) = &b.est {
                ui.label(RichText::new(format!("\u{b7} {est}")).color(body));
            }
            if failed {
                ui.label(RichText::new("\u{b7}").color(body));
                // #6191: the link wraps in the room right of the word; a long
                // "See Issues · N moves ..." ran past the card and was cut.
                let r = ui.add(Label::new(RichText::new(&b.sub).color(body).underline()).wrap().sense(Sense::click()));
                see_issues = r.on_hover_text("open the Issues card at this operation").clicked();
            }
        });
        if !failed && !b.sub.is_empty() {
            // #6441: not in `ui.horizontal` (a one-line row: the scroll area showed one line).
            // The text wraps and scrolls only past `sub_max`.
            ScrollArea::vertical()
                .id_salt("op_band_sub")
                .max_height(sub_max.max(16.0))
                .min_scrolled_height(0.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.add(Label::new(RichText::new(&b.sub).color(body)).wrap());
                });
        }
        if !failed && !b.details.is_empty() {
            ui.horizontal(|ui| {
                let text = if open { "Hide details".to_owned() } else { format!("Show {} details", b.details.len()) };
                let r = ui.add(Label::new(RichText::new(text).small().underline().color(body)).sense(Sense::click()));
                if r.clicked() {
                    open = !open;
                    ui.ctx().data_mut(|d| d.insert_temp(key, open));
                }
            });
        }
    });
    (open && !failed && !b.details.is_empty(), see_issues)
}

#[cfg(test)]
#[path = "band_tests.rs"]
mod tests;
