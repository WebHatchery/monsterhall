//! Grow the UI font atlas before the first real frame.
//!
//! Macroquad caches glyphs lazily. When a new size no longer fits, the atlas
//! doubles and its GL texture is deleted on the spot, while draw calls already
//! batched in that frame still name the old texture: WebGL reports
//! "glBindTexture called with an already deleted texture" and those glyphs
//! vanish for a frame. Caching every size the UI draws up front makes the
//! atlas reach its final size during startup instead.

use std::ops::RangeInclusive;

use macroquad_toolkit::ui::{
    draw_default_ui_font_atlas_warmup, draw_default_ui_font_text_atlas_warmup,
    prewarm_default_ui_font, prewarm_default_ui_font_text,
};

/// Physical sizes of body text, buttons, chips and fit-to-width shrinking:
/// the toolkit floor is 18, and `scaled_font_size` boosts 12-26pt styles
/// into this band at the supported 1920x1080.
const BODY_SIZES: RangeInclusive<u16> = 18..=32;
/// Physical sizes of headings and page titles, which only draw plain text.
const HEADING_SIZES: RangeInclusive<u16> = 33..=68;
const HEADING_CHARACTERS: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~—–…·×";

fn body_sizes() -> Vec<u16> {
    BODY_SIZES.collect()
}

fn heading_samples() -> Vec<(u16, &'static str)> {
    HEADING_SIZES
        .map(|size| (size, HEADING_CHARACTERS))
        .collect()
}

/// Cache every glyph the UI draws so later frames never grow the atlas.
pub fn prepare_ui_font_atlas() -> Result<(), String> {
    prewarm_default_ui_font(&body_sizes())?;
    prewarm_default_ui_font_text(&heading_samples())
}

/// Queue one off-screen draw per cached size. Present the frame afterwards,
/// before batching the first real screen.
pub fn draw_ui_font_atlas_warmup() {
    draw_default_ui_font_atlas_warmup(&body_sizes());
    draw_default_ui_font_text_atlas_warmup(&heading_samples());
}
