//! Internal art module.

use macroquad::prelude::*;
use macroquad_toolkit::colors::mix;
use macroquad_toolkit::math::hash_str;

use super::art_assets::draw_opening_story_cg;
use super::art_helpers::{
    accent_from_seed, draw_arches, draw_backdrop_texture, draw_cover_texture,
    draw_figure_silhouette, draw_round_panel, draw_scene_columns, draw_text_center,
    draw_tower_silhouette, icon_source, with_ui_textures,
};
pub use super::art_thumbnails::{
    draw_building_thumbnail, draw_egg_thumbnail, draw_floor_preview, draw_guest_silhouette,
    draw_room_thumbnail,
};
use crate::ui::theme;

pub use super::art_portrait_rendering::{
    condition_tone, draw_condition_badges, draw_species_portrait, draw_trait_icons,
    portrait_key_for_species, portrait_variant_for_id, trailing_limbs, ConditionTone, PortraitLimb,
};

#[derive(Clone, Copy)]
pub enum BackdropKind {
    MainMenu,
    Opening,
    Town,
    TownManagement,
    Chamber,
    GuildJobs,
    GuestDesk,
    Expedition,
    Profile,
    Results,
    Settings,
}

// Some atlas glyphs are only selected from data-driven labels at runtime.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum UiIcon {
    ResourceGold,
    ResourceMaterials,
    ResourceEgg,
    ResourceRelic,
    ResourceResidue,
    StatPower,
    StatCharm,
    StatEndurance,
    StatInstinct,
    ConditionFatigue,
    ConditionStress,
    ConditionInjury,
    ConditionCorruption,
    AssignIdle,
    AssignGuildJob,
    AssignResting,
    AssignExpedition,
    AssignContract,
    NavTown,
    NavPlanner,
    NavGuildJobs,
    NavContracts,
    NavHatchery,
    NavExpedition,
    NavJournal,
    NavSettings,
    NavEndDay,
    StatusAvailable,
    StatusBuilt,
    StatusLocked,
    StatusAssigned,
    StatusBlocked,
    StatusWarning,
    StatusAccepted,
    StatusCompleted,
    StatusFailed,
    MissionResourceRun,
    MissionEggHunt,
    MissionRelicRaid,
    MissionScoutRoute,
    ActionSave,
    ActionClose,
    ActionQuit,
}

impl UiIcon {
    /// Every icon in the atlas, in the order they are packed.
    ///
    /// `ui_icon_atlas.json` describes the same layout and is checked against
    /// this — the rects the code derives from an index and the rects the atlas
    /// file declares were two independent sources of truth, so repacking the
    /// sheet and updating the JSON changed nothing on screen.
    ///
    /// Test-only: nothing at play time needs to walk the set, but the checks
    /// that keep the two descriptions honest do.
    pub const ALL: &[UiIcon] = &[
        UiIcon::ResourceGold,
        UiIcon::ResourceMaterials,
        UiIcon::ResourceEgg,
        UiIcon::ResourceRelic,
        UiIcon::ResourceResidue,
        UiIcon::StatPower,
        UiIcon::StatCharm,
        UiIcon::StatEndurance,
        UiIcon::StatInstinct,
        UiIcon::ConditionFatigue,
        UiIcon::ConditionStress,
        UiIcon::ConditionInjury,
        UiIcon::ConditionCorruption,
        UiIcon::AssignIdle,
        UiIcon::AssignGuildJob,
        UiIcon::AssignResting,
        UiIcon::AssignExpedition,
        UiIcon::AssignContract,
        UiIcon::NavTown,
        UiIcon::NavPlanner,
        UiIcon::NavGuildJobs,
        UiIcon::NavContracts,
        UiIcon::NavHatchery,
        UiIcon::NavExpedition,
        UiIcon::NavJournal,
        UiIcon::NavSettings,
        UiIcon::NavEndDay,
        UiIcon::StatusAvailable,
        UiIcon::StatusBuilt,
        UiIcon::StatusLocked,
        UiIcon::StatusAssigned,
        UiIcon::StatusBlocked,
        UiIcon::StatusWarning,
        UiIcon::StatusAccepted,
        UiIcon::StatusCompleted,
        UiIcon::StatusFailed,
        UiIcon::MissionResourceRun,
        UiIcon::MissionEggHunt,
        UiIcon::MissionRelicRaid,
        UiIcon::MissionScoutRoute,
        UiIcon::ActionSave,
        UiIcon::ActionClose,
        UiIcon::ActionQuit,
    ];
}

/// The toolkit draws its own opaque page. Glaze it lightly with the hall
/// painting and keep the gilding inside the outer margin, clear of controls.
pub fn draw_menu_frame() {
    let (w, h) = (screen_width(), screen_height());
    with_ui_textures(|textures| {
        draw_cover_texture(
            &textures.town_backdrop,
            0.0,
            0.0,
            w,
            h,
            color_u8!(255, 205, 207, 36),
        );
    });
    if w < 640.0 || h < 480.0 {
        return;
    }
    let inset = (h * 0.015).clamp(10.0, 18.0);
    draw_rectangle_lines(
        inset,
        inset,
        w - inset * 2.0,
        h - inset * 2.0,
        2.0,
        theme::BORDER_1,
    );
    for (x, dx) in [(inset, 1.0), (w - inset, -1.0)] {
        for (y, dy) in [(inset, 1.0), (h - inset, -1.0)] {
            draw_line(x, y, x + dx * 54.0, y, 2.0, theme::GOLD);
            draw_line(x, y, x, y + dy * 54.0, 2.0, theme::GOLD);
            draw_poly(x, y, 4, 8.0, 0.0, theme::GOLD);
            draw_poly(x, y, 4, 5.0, 0.0, theme::PRIMARY);
        }
    }
}

pub fn draw_backdrop(kind: BackdropKind) {
    let (top, bottom, accent) = match kind {
        BackdropKind::MainMenu => (
            color_u8!(18, 10, 18, 255),
            color_u8!(66, 26, 44, 255),
            theme::GOLD,
        ),
        BackdropKind::Opening => (
            color_u8!(20, 12, 20, 255),
            color_u8!(58, 30, 45, 255),
            theme::ROSE,
        ),
        BackdropKind::Town => (
            color_u8!(19, 12, 22, 255),
            color_u8!(54, 30, 52, 255),
            theme::PRIMARY,
        ),
        BackdropKind::TownManagement => (
            color_u8!(22, 14, 20, 255),
            color_u8!(63, 34, 40, 255),
            theme::GOLD,
        ),
        BackdropKind::Chamber => (
            color_u8!(18, 10, 24, 255),
            color_u8!(53, 24, 67, 255),
            theme::INFO,
        ),
        BackdropKind::GuildJobs => (
            color_u8!(24, 10, 18, 255),
            color_u8!(84, 28, 44, 255),
            theme::ROSE,
        ),
        BackdropKind::GuestDesk => (
            color_u8!(20, 12, 22, 255),
            color_u8!(65, 31, 51, 255),
            theme::ROSE,
        ),
        BackdropKind::Expedition => (
            color_u8!(16, 11, 19, 255),
            color_u8!(54, 30, 58, 255),
            theme::WARNING,
        ),
        BackdropKind::Profile => (
            color_u8!(18, 10, 18, 255),
            color_u8!(62, 26, 50, 255),
            theme::ROSE,
        ),
        BackdropKind::Results => (
            color_u8!(20, 12, 18, 255),
            color_u8!(70, 38, 32, 255),
            theme::GOLD,
        ),
        BackdropKind::Settings => (
            color_u8!(18, 10, 18, 255),
            color_u8!(48, 26, 52, 255),
            theme::PRIMARY,
        ),
    };

    let width = screen_width();
    let height = screen_height();
    if draw_backdrop_texture(kind, width, height) {
        if matches!(kind, BackdropKind::MainMenu) {
            return;
        }

        draw_rectangle(
            0.0,
            0.0,
            width,
            height,
            Color::new(top.r, top.g, top.b, 0.32),
        );
        draw_rectangle(
            0.0,
            0.0,
            width,
            92.0,
            Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.42),
        );
        draw_rectangle(
            0.0,
            height - 96.0,
            width,
            96.0,
            Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.34),
        );
        draw_arches(width, height, accent);
        return;
    }

    let steps = 16;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let band_y = height * t;
        let color = mix(top, bottom, t);
        draw_rectangle(0.0, band_y, width, height / steps as f32 + 1.0, color);
    }

    for i in 0..5 {
        let alpha = 0.12 - i as f32 * 0.018;
        draw_circle(
            width * (0.15 + i as f32 * 0.18),
            height * (0.15 + (i % 2) as f32 * 0.08),
            160.0 + i as f32 * 44.0,
            Color::new(accent.r, accent.g, accent.b, alpha.max(0.03)),
        );
    }

    draw_tower_silhouette(
        width * 0.78,
        height * 0.16,
        width * 0.16,
        height * 0.6,
        accent,
    );
    draw_arches(width, height, accent);
}

pub fn draw_town_overview_backdrop() {
    let width = screen_width();
    let height = screen_height();

    with_ui_textures(|textures| {
        draw_cover_texture(
            &textures.town_overview_backdrop,
            0.0,
            0.0,
            width,
            height,
            WHITE,
        );
    });

    draw_rectangle(0.0, 0.0, width, height, Color::new(0.06, 0.03, 0.07, 0.28));
    draw_rectangle(
        0.0,
        0.0,
        width,
        92.0,
        Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.58),
    );
    draw_rectangle(
        0.0,
        height - 88.0,
        width,
        88.0,
        Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.54),
    );
    draw_rectangle(
        0.0,
        84.0,
        width * 0.52,
        height - 162.0,
        Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.16),
    );
}

pub fn draw_ui_icon(icon: UiIcon, x: f32, y: f32, size: f32, tint: Color) {
    with_ui_textures(|textures| {
        draw_texture_ex(
            &textures.icon_atlas,
            x,
            y,
            tint,
            DrawTextureParams {
                source: Some(icon_source(icon)),
                dest_size: Some(vec2(size, size)),
                ..Default::default()
            },
        );
    });
}

pub fn icon_for_metric_label(label: &str) -> Option<UiIcon> {
    let normalized = label.to_ascii_lowercase();
    if normalized.contains("gold") {
        Some(UiIcon::ResourceGold)
    } else if normalized.contains("material") {
        Some(UiIcon::ResourceMaterials)
    } else if normalized.contains("egg") {
        Some(UiIcon::ResourceEgg)
    } else if normalized.contains("relic") {
        Some(UiIcon::ResourceRelic)
    } else if normalized.contains("residue") {
        Some(UiIcon::ResourceResidue)
    } else if normalized.contains("debt") || normalized.contains("risk") {
        Some(UiIcon::StatusWarning)
    } else if normalized.contains("power") {
        Some(UiIcon::StatPower)
    } else if normalized.contains("charm") {
        Some(UiIcon::StatCharm)
    } else if normalized.contains("endurance") {
        Some(UiIcon::StatEndurance)
    } else if normalized.contains("instinct") {
        Some(UiIcon::StatInstinct)
    } else if normalized.contains("fatigue") {
        Some(UiIcon::ConditionFatigue)
    } else if normalized.contains("stress") {
        Some(UiIcon::ConditionStress)
    } else if normalized.contains("injury") {
        Some(UiIcon::ConditionInjury)
    } else if normalized.contains("corruption") {
        Some(UiIcon::ConditionCorruption)
    } else if normalized.contains("success") {
        Some(UiIcon::StatusCompleted)
    } else if normalized == "built" || normalized.contains("built count") {
        Some(UiIcon::StatusBuilt)
    } else {
        None
    }
}
pub fn draw_story_cg(title: &str, x: f32, y: f32, w: f32, h: f32, seed: &str) {
    if draw_opening_story_cg(x, y, w, h) {
        draw_round_panel(
            x,
            y,
            w,
            h,
            Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.12),
            theme::ROSE,
        );
        return;
    }

    let seed = hash_str(seed);
    let accent = accent_from_seed(seed);
    draw_round_panel(
        x,
        y,
        w,
        h,
        Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.92),
        accent,
    );
    draw_scene_columns(x, y, w, h, accent);
    draw_figure_silhouette(x + w * 0.26, y + h * 0.18, w * 0.18, h * 0.64, accent, 0.85);
    draw_figure_silhouette(
        x + w * 0.56,
        y + h * 0.12,
        w * 0.16,
        h * 0.7,
        mix(accent, WHITE, 0.2),
        0.8,
    );
    draw_text_center(
        title,
        x + 16.0,
        y + h - 36.0,
        w - 32.0,
        22.0,
        20.0,
        theme::TEXT_STRONG,
    );
}
