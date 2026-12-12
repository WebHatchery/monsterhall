//! Internal input module.

use macroquad::time::get_time;

use super::*;

impl Game {
    pub(super) fn handle_keyboard_shortcuts(&mut self) {
        let Some(data) = self.data.as_ref() else {
            return;
        };

        // Escape closes the window-size sheet; otherwise it is left for the
        // shared menu.
        if self.is_settings_open && macroquad_toolkit::menu::take_escape() {
            self.is_settings_open = false;
            self.settings_status = None;
            return;
        }

        if !data.config.input.keyboard_shortcuts_enabled || self.is_settings_open {
            return;
        }

        let shortcut_action = match &self.phase {
            GamePhase::Loading(_) => None,
            GamePhase::MainMenu(menu_state) => {
                if is_key_pressed(KeyCode::N) || is_key_pressed(KeyCode::Enter) {
                    Some(UiAction::StartNewGame)
                } else if menu_state.has_save_file
                    && (is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::Space))
                {
                    Some(UiAction::ContinueGame)
                } else {
                    None
                }
            }
            GamePhase::OpeningChapter(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else {
                    None
                }
            }
            GamePhase::TownOverview(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else if is_key_pressed(KeyCode::Enter) {
                    Some(UiAction::ResolveDay)
                } else {
                    None
                }
            }
            GamePhase::MonsterProfile(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else {
                    None
                }
            }
            GamePhase::TownManagement(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else {
                    None
                }
            }
            GamePhase::ContractDesk(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else {
                    None
                }
            }
            GamePhase::HatcheryManagement(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else {
                    None
                }
            }
            GamePhase::Journal(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else {
                    None
                }
            }
            GamePhase::GuildHallManagement(_) => {
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else if is_key_pressed(KeyCode::Enter) {
                    Some(UiAction::ResolveDay)
                } else {
                    None
                }
            }
            GamePhase::ExpeditionPlanning(s) => {
                if !matches!(
                    s.view,
                    crate::state::ExpeditionView::Route | crate::state::ExpeditionView::Party
                ) {
                    return;
                }
                if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::S) {
                    Some(UiAction::SaveGame)
                } else if is_key_pressed(KeyCode::Enter) {
                    Some(UiAction::ResolveDay)
                } else {
                    None
                }
            }
            GamePhase::HatchReveal(hatch_state) => {
                if hatch_state.is_complete(get_time())
                    && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
                {
                    Some(UiAction::ContinueAfterHatch)
                } else {
                    None
                }
            }
            GamePhase::DayResults(_) => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    Some(UiAction::ContinueAfterResults)
                } else {
                    None
                }
            }
            GamePhase::CampaignEnding | GamePhase::Credits => None,
        };

        if shortcut_action.is_some() {
            self.pending_action = shortcut_action;
        }
    }

    pub(super) fn update_phase(&mut self) {
        if let GamePhase::Loading(loading_state) = &self.phase {
            if loading_state.is_ready && self.data.is_some() {
                self.phase = GamePhase::MainMenu(self.main_menu_state());
            }
        }
    }

    pub(super) fn handle_mouse_wheel(&mut self) {
        if let (GamePhase::ContractDesk(s), Some(data), Some(game)) =
            (&mut self.phase, &self.data, &self.game_state)
        {
            crate::ui::screens::contract_desk::update_scroll(data, game, s);
            return;
        }
        if let (GamePhase::ExpeditionPlanning(s), Some(data), Some(game)) =
            (&mut self.phase, &self.data, &self.game_state)
        {
            crate::ui::screens::expedition_planning_sections::update_scroll(data, game, s);
            return;
        }
        let (_, wheel_y) = mouse_wheel();
        if wheel_y == 0.0 {
            return;
        }

        let Some(game_state) = self.game_state.as_ref() else {
            return;
        };

        match &mut self.phase {
            GamePhase::HatcheryManagement(state) => {
                // Geometry from the screen's own layout rather than a second
                // copy. Every number in the old copy had gone stale: it claimed
                // the full screen width, so hovering the detail panel scrolled
                // the egg list, and its fixed vertical band missed the panel's
                // top and most of its bottom. The visible row count was a
                // hardcoded 4 against a panel that now holds eight.
                let layout = crate::ui::hatchery_management_layout();
                let (inventory_x, inventory_y, inventory_width, inventory_height) =
                    layout.inventory_rect();
                let (mouse_x, mouse_y) = mouse_position();

                if mouse_x < inventory_x
                    || mouse_x > inventory_x + inventory_width
                    || mouse_y < inventory_y
                    || mouse_y > inventory_y + inventory_height
                {
                    return;
                }

                let visible_rows = layout.egg_rows_visible();
                let max_scroll = game_state.egg_inventory.len().saturating_sub(visible_rows);
                if max_scroll == 0 {
                    state.inventory_scroll = 0;
                    return;
                }

                if wheel_y < 0.0 {
                    state.inventory_scroll = (state.inventory_scroll + 1).min(max_scroll);
                } else {
                    state.inventory_scroll = state.inventory_scroll.saturating_sub(1);
                }
            }
            GamePhase::Journal(state) => {
                // Same treatment: the log panel's height follows the window, and
                // this carried a fixed 720 that overshot it by 60px at 1080p and
                // by 420px at 720p, so the wheel scrolled the log while the
                // cursor was over the footer.
                let (log_x, log_y, log_width, log_height) = crate::ui::journal_log_rect();
                let (mouse_x, mouse_y) = mouse_position();

                if mouse_x < log_x
                    || mouse_x > log_x + log_width
                    || mouse_y < log_y
                    || mouse_y > log_y + log_height
                {
                    return;
                }

                let visible_rows = crate::ui::journal_visible_rows();
                let max_scroll = game_state.event_log.len().saturating_sub(visible_rows);
                if max_scroll == 0 {
                    state.event_log_scroll = 0;
                    return;
                }

                // A page a tick, like every other long list in this game. The
                // log is never trimmed and reaches ~4,600 entries by day 365, so
                // stepping one row meant 4,574 wheel ticks to reach the start of
                // the campaign on the screen whose subtitle offers to show it.
                if wheel_y < 0.0 {
                    state.event_log_scroll = state
                        .event_log_scroll
                        .saturating_add(visible_rows)
                        .min(max_scroll);
                } else {
                    state.event_log_scroll = state.event_log_scroll.saturating_sub(visible_rows);
                }
            }
            _ => {}
        }
    }
}
