//! Internal hatchery management module.

use crate::data::GameData;
use crate::state::{GameState, HatcheryManagementState};
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_backdrop, BackdropKind};

use super::hatchery_management_detail::draw_selected_egg_panel;
use super::hatchery_management_sections::{
    draw_footer, draw_header, draw_inventory_panel, draw_status_panel, is_roster_at_cap,
    unlocked_species_ids_for_egg, HatcheryManagementLayout,
};
use super::hatchery_replacement::draw_replacement_workflow;
use crate::ui::feedback::draw_inline_error;

pub fn draw_hatchery_management(
    data: &GameData,
    chamber_state: &HatcheryManagementState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::Chamber);

    let mut layout = HatcheryManagementLayout::new();

    if let Some(action) = draw_header(data) {
        return Some(action);
    }

    if is_roster_at_cap(data, game_state) {
        if let Some(egg) = chamber_state
            .selected_egg_id
            .as_ref()
            .and_then(|id| game_state.egg_inventory.iter().find(|egg| &egg.id == id))
        {
            layout.detail_x = layout.left_margin;
            layout.detail_w = layout.content_width;
            layout.content_y = 94.0;
            layout.content_h = layout.footer_y - layout.content_y - 12.0;
            let species_ids = unlocked_species_ids_for_egg(game_state, egg);
            if let Some(action) = draw_replacement_workflow(
                data,
                chamber_state,
                game_state,
                egg,
                &species_ids,
                &layout,
                layout.content_y,
            ) {
                return Some(action);
            }
            if let Some(error) = last_error {
                draw_inline_error(
                    layout.detail_x + 24.0,
                    layout.footer_y - 26.0,
                    layout.detail_w - 48.0,
                    error,
                );
            }
            return draw_footer(data, &layout);
        }
    }

    draw_status_panel(data, chamber_state, game_state, &layout);

    if let Some(action) = draw_inventory_panel(data, chamber_state, game_state, &layout) {
        return Some(action);
    }
    if let Some(action) = draw_selected_egg_panel(
        data,
        game_state,
        super::hatchery_management_sections::selected_egg(chamber_state, game_state),
        last_error,
        &layout,
    ) {
        return Some(action);
    }
    if let Some(action) = draw_footer(data, &layout) {
        return Some(action);
    }

    None
}
