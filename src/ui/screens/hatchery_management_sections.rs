//! Internal hatchery management sections module.

use macroquad::prelude::{screen_height, screen_width};

use crate::data::GameData;
use crate::engine::effective_population_cap;
use crate::state::{EggIncubationState, EggState, GameState, HatcheryManagementState};
use crate::ui::actions::UiAction;
use crate::ui::art::draw_egg_thumbnail;
use crate::ui::chrome::{draw_screen_header, draw_standard_gameplay_footer, draw_top_utility_bar};
use crate::ui::core::{draw_body_text_in_box, secondary_button};
use crate::ui::view_models::{egg_quality_label, floor_name_by_id};
use crate::ui::{layout, theme};
/// Height of one egg row in the inventory column.
pub(super) const EGG_ROW_H: f32 = 92.0;
/// Space above the first egg row, inside the panel.
pub(super) const EGG_LIST_HEADER_H: f32 = 42.0;

pub struct HatcheryManagementLayout {
    pub left_margin: f32,
    pub content_width: f32,
    pub inventory_w: f32,
    pub detail_x: f32,
    pub detail_w: f32,
    pub content_y: f32,
    pub content_h: f32,
    pub footer_y: f32,
}

impl HatcheryManagementLayout {
    pub fn new() -> Self {
        let left_margin = layout::OUTER_MARGIN;
        let content_width = screen_width() - left_margin * 2.0;
        let inventory_w = 348.0;
        let detail_x = left_margin + inventory_w + layout::SECTION_GAP;
        let detail_w = content_width - inventory_w - layout::SECTION_GAP;
        let content_y = 92.0;
        let footer_y = screen_height() - layout::FOOTER_BOTTOM_MARGIN - layout::FOOTER_H;
        let content_h = (footer_y - content_y - layout::SECTION_GAP).max(420.0);

        Self {
            left_margin,
            content_width,
            inventory_w,
            detail_x,
            detail_w,
            content_y,
            content_h,
            footer_y,
        }
    }

    /// Egg rows the inventory column can actually hold.
    ///
    /// Was a hardcoded `4` — the number of rows that fit when the panel had a
    /// fixed height. The panel grew to fill the screen, so on a 1080p display it
    /// drew four rows into space that holds eight, leaving half the column empty
    /// and making the player scroll twice as far as the panel needed.
    pub fn egg_rows_visible(&self) -> usize {
        (((self.content_h - EGG_LIST_HEADER_H - 58.) / EGG_ROW_H).floor() as usize).max(1)
    }

    /// The inventory column's rectangle, so the mouse-wheel handler scrolls
    /// where the list actually is. It carried its own copy of these numbers and
    /// every one of them had gone stale: it claimed the full screen width, so
    /// hovering the detail panel scrolled the egg list, and a fixed 230..666 band
    /// that missed the panel's top and most of its bottom.
    pub fn inventory_rect(&self) -> (f32, f32, f32, f32) {
        (
            self.left_margin,
            self.content_y,
            self.inventory_w,
            self.content_h,
        )
    }
}

pub(super) fn draw_header(data: &GameData) -> Option<UiAction> {
    if let Some(action) = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu)
    {
        return Some(action);
    }
    draw_screen_header(
        &data.ui_text.hatchery_management.title,
        &data.ui_text.hatchery_management.subtitle,
    );
    None
}

pub(super) fn selected_egg<'a>(
    chamber_state: &HatcheryManagementState,
    game_state: &'a GameState,
) -> Option<&'a EggState> {
    chamber_state
        .selected_egg_id
        .as_ref()
        .and_then(|egg_id| {
            game_state
                .egg_inventory
                .iter()
                .find(|egg| &egg.id == egg_id)
        })
        .or_else(|| game_state.egg_inventory.first())
}

pub(super) fn unlocked_species_ids_for_egg(game_state: &GameState, egg: &EggState) -> Vec<String> {
    if egg.incubation_state == EggIncubationState::ReadyToHatch {
        return egg.selected_species_id.iter().cloned().collect();
    }
    egg.possible_species_ids
        .iter()
        .filter(|species_id| game_state.town.unlocked_species_ids.contains(*species_id))
        .cloned()
        .collect::<Vec<_>>()
}

pub(super) fn is_roster_at_cap(data: &GameData, game_state: &GameState) -> bool {
    game_state.monsters.len() >= effective_population_cap(data, game_state)
}

pub(super) fn draw_inventory_panel(
    data: &GameData,
    chamber_state: &HatcheryManagementState,
    game_state: &GameState,
    layout: &HatcheryManagementLayout,
) -> Option<UiAction> {
    let t = &data.ui_text.hatchery_management;
    let total = game_state.egg_inventory.len();
    let x = layout.left_margin;
    let y = layout.content_y;
    let w = layout.inventory_w;
    if total == 0 {
        draw_body_text_in_box(
            &t.inventory_empty_title,
            x,
            y + 24.,
            600.,
            60.,
            26.,
            theme::TEXT_STRONG,
        );
        if secondary_button(
            x,
            y + 98.,
            328.,
            48.,
            &data.ui_text.common.expedition_desk_button,
        ) {
            return Some(UiAction::OpenExpeditionPlanning);
        }
        return None;
    }
    let count = layout.egg_rows_visible();
    let max = total.saturating_sub(count);
    let start = chamber_state.inventory_scroll.min(max);
    draw_body_text_in_box(
        &format!(
            "{}  {}–{} / {}",
            t.inventory_panel_title,
            start + 1,
            (start + count).min(total),
            total
        ),
        x,
        y,
        w,
        38.,
        18.,
        theme::GOLD,
    );
    for (i, egg) in game_state
        .egg_inventory
        .iter()
        .skip(start)
        .take(count)
        .enumerate()
    {
        let top = y + EGG_LIST_HEADER_H + i as f32 * EGG_ROW_H;
        let active = selected_egg(chamber_state, game_state).is_some_and(|e| e.id == egg.id);
        macroquad::prelude::draw_rectangle(
            x,
            top,
            w,
            86.,
            if active {
                theme::PRIMARY
            } else {
                theme::PANEL_0
            },
        );
        draw_egg_thumbnail(egg, x + 6., top + 5., 66., 76.);
        draw_body_text_in_box(
            &format!("{} · {}", egg.id, egg_quality_label(data, egg)),
            x + 82.,
            top + 6.,
            w - 90.,
            30.,
            16.,
            theme::TEXT_STRONG,
        );
        draw_body_text_in_box(
            &floor_name_by_id(data, &egg.source_floor_id),
            x + 82.,
            top + 38.,
            w - 90.,
            46.,
            15.,
            theme::TEXT_BODY,
        );
        if macroquad_toolkit::input::was_clicked(x, top, w, 86.) {
            return Some(UiAction::SelectChamberEgg(egg.id.clone()));
        }
    }
    let bottom = y + EGG_LIST_HEADER_H + count as f32 * EGG_ROW_H;
    if start > 0 && secondary_button(x, bottom, 164., 46., &t.scroll_previous_button) {
        return Some(UiAction::ShowHatcheryInventoryPage(
            start.saturating_sub(count),
        ));
    }
    if start < max && secondary_button(x + 180., bottom, 164., 46., &t.scroll_next_button) {
        return Some(UiAction::ShowHatcheryInventoryPage(
            (start + count).min(max),
        ));
    }
    None
}

pub(super) fn draw_footer(data: &GameData, layout: &HatcheryManagementLayout) -> Option<UiAction> {
    draw_standard_gameplay_footer(
        data,
        layout.left_margin,
        layout.footer_y,
        layout.content_width,
        Some(UiAction::OpenHatcheryManagement),
    )
}
