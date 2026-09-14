//! Runtime portrait rendering, trait icons, and condition badges.

use macroquad::prelude::*;
use macroquad_toolkit::colors::mix;
use macroquad_toolkit::math::hash_str;
use macroquad_toolkit::ui::TextStyle;
use macroquad_toolkit::ui::draw_ui_text_ex;

use crate::data::GameData;
use crate::state::CompanionState;
use crate::ui::theme;
use crate::ui::view_models::species_name_by_id;

use super::art_helpers::{
    accent_from_seed, draw_cover_texture, draw_figure_silhouette, draw_icon_glyph, draw_round_panel,
    with_ui_textures,
};

pub fn draw_species_portrait(
    data: &GameData,
    monster: &CompanionState,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    let seed_key = format!("{}:{}", monster.species_id, monster.name);
    let seed = hash_str(&seed_key);
    let accent = accent_from_seed(seed);
    let species_name = species_name_by_id(data, &monster.species_id);

    draw_round_panel(
        x,
        y,
        w,
        h,
        Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.94),
        accent,
    );
    let use_boy_portrait = portrait_variant_for_id(&monster.id);
    let portrait_key = portrait_key_for_species(data, &monster.species_id);
    let has_generated_portrait = with_ui_textures(|textures| {
        textures
            .portraits
            .iter()
            .find(|(key, _, _)| portrait_key == Some(*key))
            .map(|(_, girl_texture, boy_texture)| {
                let texture = if use_boy_portrait {
                    boy_texture
                } else {
                    girl_texture
                };
                draw_cover_texture(texture, x + 8.0, y + 8.0, w - 16.0, h - 16.0, WHITE);
                true
            })
            .unwrap_or(false)
    });
    if has_generated_portrait {
        return;
    }
    for band in 0..6 {
        let t = band as f32 / 5.0;
        let band_color = mix(Color::new(0.12, 0.1, 0.14, 0.95), accent, t * 0.5);
        draw_rectangle(
            x + 10.0,
            y + 10.0 + (h - 20.0) * t,
            w - 20.0,
            (h - 20.0) / 6.0 + 1.0,
            band_color,
        );
    }

    draw_figure_silhouette(x + w * 0.22, y + h * 0.1, w * 0.56, h * 0.72, accent, 0.9);
    if monster.species_id.contains("harpy") || species_name.to_ascii_lowercase().contains("harpy") {
        draw_triangle(
            vec2(x + w * 0.24, y + h * 0.46),
            vec2(x + w * 0.08, y + h * 0.68),
            vec2(x + w * 0.28, y + h * 0.64),
            Color::new(accent.r, accent.g, accent.b, 0.72),
        );
        draw_triangle(
            vec2(x + w * 0.76, y + h * 0.46),
            vec2(x + w * 0.92, y + h * 0.68),
            vec2(x + w * 0.72, y + h * 0.64),
            Color::new(accent.r, accent.g, accent.b, 0.72),
        );
    }
    if monster.species_id.contains("lamia") || monster.species_id.contains("golemkin") {
        for limb in trailing_limbs(x, y, w, h, seed) {
            draw_line(
                limb.start_x,
                limb.start_y,
                limb.end_x,
                limb.end_y,
                limb.thickness,
                Color::new(accent.r, accent.g, accent.b, 0.68),
            );
        }
    }
}

pub fn portrait_key_for_species<'a>(
    data: &'a GameData,
    species_id: &str,
) -> Option<&'a str> {
    data.species
        .species
        .iter()
        .find(|species| species.id == species_id)
        .map(|species| species.portrait_key.as_str())
}

/// Keeps the presentation variant stable across every screen and save/load cycle
/// without changing gameplay state or species eligibility.
pub fn portrait_variant_for_id(companion_id: &str) -> bool {
    hash_str(companion_id).is_multiple_of(2)
}

/// One of the four trailing limbs a lamia or golemkin portrait draws.
pub struct PortraitLimb {
    pub start_x: f32,
    pub start_y: f32,
    pub end_x: f32,
    pub end_y: f32,
    pub thickness: f32,
}

/// Where those limbs go, as fractions of the portrait rather than in pixels.
///
/// They were authored in absolute pixels — 18 apart at the top, 28 at the
/// bottom, with 12 of sway — which fits the profile screen's large portrait and
/// runs roughly forty pixels past the right edge of the 72-pixel portrait on a
/// roster card. Every golemkin and lamia on the Town Overview drew a line
/// straight through her own skills and bond. No capture could show it until the
/// harness stopped filling the roster with twenty of one species.
pub fn trailing_limbs(x: f32, y: f32, w: f32, h: f32, seed: u32) -> Vec<PortraitLimb> {
    let inset = w * 0.08;
    let inside = |value: f32| value.clamp(x + inset, x + w - inset);
    (0..4)
        .map(|index| {
            let sway = (index as f32 * 31.0 + (seed % 17) as f32).sin() * w * 0.08;
            PortraitLimb {
                start_x: inside(x + w * 0.42 + index as f32 * w * 0.12),
                start_y: y + h * 0.62,
                end_x: inside(x + w * 0.28 + index as f32 * w * 0.19 + sway),
                end_y: y + h * 0.9,
                thickness: (w * 0.04).clamp(2.0, 6.0),
            }
        })
        .collect()
}

pub fn draw_trait_icons(data: &GameData, trait_ids: &[String], x: f32, y: f32, w: f32) {
    if trait_ids.is_empty() {
        draw_ui_text_ex(
            "No traits",
            x,
            y + 18.0,
            TextStyle::new(18.0, theme::TEXT_DIM).params(),
        );
        return;
    }

    let cell = 34.0;
    let per_row = (w / (cell + 8.0)).max(1.0) as usize;
    for (index, trait_id) in trait_ids.iter().enumerate() {
        let Some(trait_data) = data
            .traits
            .traits
            .iter()
            .find(|entry| entry.id == *trait_id)
        else {
            continue;
        };
        let col = index % per_row;
        let row = index / per_row;
        let cell_x = x + col as f32 * (cell + 8.0);
        let cell_y = y + row as f32 * (cell + 8.0);
        let accent = accent_from_seed(hash_str(&trait_data.icon_key));
        draw_round_panel(
            cell_x,
            cell_y,
            cell,
            cell,
            Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.94),
            accent,
        );
        draw_icon_glyph(cell_x + 8.0, cell_y + 8.0, 18.0, accent, index as u32 + 20);
    }
}

/// How hard a condition meter is biting, which is the whole reason the badges
/// are on the card the Rest button lives on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionTone {
    /// Inside its allowance: costing the guild nothing yet.
    Calm,
    /// Past its allowance, so it is taking output off everything she does.
    Strained,
    /// At the cap the meters are held to; nothing worse can happen to it.
    Spent,
}

/// Read from the authored allowances rather than a threshold invented here, so
/// the badge turns at exactly the point the engine starts charging her for it.
pub fn condition_tone(value: u32, allowance: u32, max_meter: u32) -> ConditionTone {
    if max_meter > 0 && value >= max_meter {
        ConditionTone::Spent
    } else if value > allowance {
        ConditionTone::Strained
    } else {
        ConditionTone::Calm
    }
}

pub fn draw_condition_badges(data: &GameData, monster: &CompanionState, x: f32, y: f32, w: f32) {
    // Every badge used to draw in one fixed colour per meter, so a companion at
    // 88 fatigue was indistinguishable from one at 0 on the card whose Rest
    // button is the decision they inform. No capture could show it either,
    // because until this pass the harness gave every copy a zeroed condition.
    let effects = &data.config.day_cycle.condition_effects;
    let max_meter = effects.max_meter;
    let tone_color = |tone: ConditionTone, accent: Color| match tone {
        ConditionTone::Calm => theme::TEXT_MUTED,
        ConditionTone::Strained => accent,
        ConditionTone::Spent => theme::DANGER,
    };
    let badges = [
        (
            "F",
            monster.fatigue,
            tone_color(
                condition_tone(monster.fatigue, effects.fatigue_allowance, max_meter),
                color_u8!(205, 175, 90, 255),
            ),
        ),
        (
            "S",
            monster.stress,
            tone_color(
                condition_tone(monster.stress, effects.stress_allowance, max_meter),
                color_u8!(205, 122, 111, 255),
            ),
        ),
        (
            "I",
            monster.injury,
            tone_color(
                condition_tone(monster.injury, effects.injury_allowance, max_meter),
                color_u8!(191, 92, 92, 255),
            ),
        ),
        // Instability has no allowance — it is not a cost, it is the meter the
        // tower changes her with — so it only says whether it has started.
        (
            "C",
            monster.corruption,
            if monster.corruption > 0 {
                color_u8!(161, 98, 185, 255)
            } else {
                theme::TEXT_MUTED
            },
        ),
    ];
    let badge_w = (w - 18.0) / 4.0;
    for (index, (label, value, accent)) in badges.iter().enumerate() {
        let badge_x = x + index as f32 * (badge_w + 6.0);
        draw_round_panel(
            badge_x,
            y,
            badge_w,
            30.0,
            Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.92),
            *accent,
        );
        draw_ui_text_ex(
            label,
            badge_x + 8.0,
            y + 19.0,
            TextStyle::new(18.0, theme::TEXT_STRONG).params(),
        );
        draw_ui_text_ex(
            &format!("{value}"),
            badge_x + 24.0,
            y + 19.0,
            TextStyle::new(18.0, theme::TEXT_BODY).params(),
        );
    }
}
