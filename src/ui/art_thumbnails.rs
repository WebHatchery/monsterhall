//! Authored thumbnail dispatch with procedural scene fallbacks.

use macroquad::prelude::*;
use macroquad_toolkit::math::hash_str;

use super::art_assets::{
    draw_building_thumbnail_art, draw_egg_art, draw_floor_thumbnail_art, draw_patron_art,
    draw_room_thumbnail_art,
};
use super::art_helpers::{
    accent_from_seed, draw_building_scene, draw_cover_texture, draw_figure_silhouette,
    draw_floor_scene, draw_room_scene, draw_round_panel, draw_text_center, with_ui_textures,
};
use crate::data::{BuildingData, GuildRoomData, TowerFloorData};
use crate::state::{ContractState, EggState};
use crate::ui::theme;

pub fn draw_guest_silhouette(request: &ContractState, x: f32, y: f32, w: f32, h: f32) {
    let seed = hash_str(&request.guest_name);
    let accent = accent_from_seed(seed);
    draw_round_panel(
        x,
        y,
        w,
        h,
        Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.92),
        accent,
    );
    let has_authored_art =
        draw_patron_art(&request.archetype_id, x + 8.0, y + 8.0, w - 16.0, h - 36.0);
    if !has_authored_art {
        draw_figure_silhouette(x + w * 0.26, y + h * 0.12, w * 0.48, h * 0.72, accent, 0.78);
        draw_line(
            x + w * 0.6,
            y + h * 0.34,
            x + w * 0.77,
            y + h * 0.84,
            5.0,
            Color::new(accent.r, accent.g, accent.b, 0.8),
        );
    }
    draw_text_center(
        &request.guest_name,
        x + 10.0,
        y + h - 28.0,
        w - 20.0,
        18.0,
        16.0,
        theme::TEXT_BODY,
    );
}

pub fn draw_room_thumbnail(room: &GuildRoomData, x: f32, y: f32, w: f32, h: f32) {
    let accent = accent_from_seed(hash_str(&room.id));
    draw_round_panel(
        x,
        y,
        w,
        h,
        Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.92),
        accent,
    );
    let has_authored_thumbnail =
        draw_room_thumbnail_art(&room.id, x + 8.0, y + 8.0, w - 16.0, h - 16.0);
    if has_authored_thumbnail {
        return;
    }
    let has_generated_scene = with_ui_textures(|textures| {
        let texture = match room.id.as_str() {
            "common_room" => &textures.common_room_job,
            "packroom_annex" => &textures.packroom_annex_job,
            "nursery_wing" => &textures.nursery_wing_job,
            "reception_hall" => &textures.reception_hall_job,
            _ => return false,
        };
        draw_cover_texture(texture, x + 8.0, y + 8.0, w - 16.0, h - 16.0, WHITE);
        true
    });
    if has_generated_scene {
        return;
    }
    draw_room_scene(&room.id, x + 8.0, y + 8.0, w - 16.0, h - 16.0, accent);
}

pub fn draw_floor_preview(floor: &TowerFloorData, x: f32, y: f32, w: f32, h: f32) {
    let accent = accent_from_seed(hash_str(&floor.id));
    draw_round_panel(
        x,
        y,
        w,
        h,
        Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.92),
        accent,
    );
    if !draw_floor_thumbnail_art(&floor.id, x + 8.0, y + 8.0, w - 16.0, h - 16.0) {
        draw_floor_scene(&floor.id, x + 8.0, y + 8.0, w - 16.0, h - 16.0, accent);
    }
}

pub fn draw_building_thumbnail(building: &BuildingData, x: f32, y: f32, w: f32, h: f32) {
    let accent = accent_from_seed(hash_str(&building.id));
    draw_round_panel(
        x,
        y,
        w,
        h,
        Color::new(theme::PANEL_0.r, theme::PANEL_0.g, theme::PANEL_0.b, 0.92),
        accent,
    );
    if !draw_building_thumbnail_art(&building.id, x + 8.0, y + 8.0, w - 16.0, h - 16.0) {
        draw_building_scene(&building.id, x + 8.0, y + 8.0, w - 16.0, h - 16.0, accent);
    }
}

pub fn draw_egg_thumbnail(egg: &EggState, x: f32, y: f32, w: f32, h: f32) {
    let seed = hash_str(&egg.id);
    let accent = accent_from_seed(seed);
    draw_round_panel(
        x,
        y,
        w,
        h,
        Color::new(theme::BG_1.r, theme::BG_1.g, theme::BG_1.b, 0.94),
        accent,
    );
    if draw_egg_art(x + 8.0, y + 8.0, w - 16.0, h - 16.0) {
        return;
    }
    let shell = Color::new(
        accent.r * 0.9 + 0.1,
        accent.g * 0.9 + 0.1,
        accent.b * 0.95 + 0.05,
        1.0,
    );
    draw_ellipse(x + w * 0.5, y + h * 0.5, w * 0.24, h * 0.3, 0.0, shell);
    draw_ellipse_lines(x + w * 0.5, y + h * 0.5, w * 0.24, h * 0.3, 0.0, 4.0, WHITE);
    for i in 0..4 {
        draw_circle(
            x + w * (0.39 + i as f32 * 0.08),
            y + h * (0.34 + (i % 2) as f32 * 0.1),
            4.0 + (seed % 3) as f32,
            Color::new(1.0, 1.0, 1.0, 0.45),
        );
    }
}
