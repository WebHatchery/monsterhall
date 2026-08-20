//! Hatchery actions and reveal transitions.

use std::collections::HashSet;

use crate::state::{HatchRevealReturn, HatchRevealState};

use super::*;

impl Game {
    pub(super) fn hatch_selected_egg_with_reveal(
        &mut self,
        egg_id: &str,
        species_id_override: Option<&str>,
    ) {
        let inventory_scroll = match &self.phase {
            GamePhase::HatcheryManagement(state) => state.inventory_scroll,
            _ => 0,
        };
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };
        let Some(game_state) = self.game_state.as_mut() else {
            self.last_error = Some("No campaign is active.".to_owned());
            return;
        };

        let Some(egg_snapshot) = game_state
            .egg_inventory
            .iter()
            .find(|egg| egg.id == egg_id)
            .cloned()
        else {
            self.last_error = Some(format!("Unknown egg id '{egg_id}'."));
            return;
        };
        let existing_monster_ids = game_state
            .monsters
            .iter()
            .map(|monster| monster.id.clone())
            .collect::<HashSet<_>>();

        match hatch_selected_egg(data, game_state, egg_id, species_id_override) {
            Ok(_) => {
                let monster_id = game_state
                    .monsters
                    .iter()
                    .rev()
                    .find(|monster| !existing_monster_ids.contains(&monster.id))
                    .or_else(|| game_state.monsters.last())
                    .map(|monster| monster.id.clone());

                let Some(monster_id) = monster_id else {
                    self.last_error = Some(
                        "Hatch completed, but the new companion could not be identified."
                            .to_owned(),
                    );
                    return;
                };

                self.phase = GamePhase::HatchReveal(HatchRevealState::new(
                    egg_snapshot,
                    monster_id,
                    self.now_seconds,
                    HatchRevealReturn::HatcheryManagement { inventory_scroll },
                ));
                self.last_error = None;
                self.autosave_game_state();
            }
            Err(message) => {
                self.last_error = Some(message);
            }
        }
    }

    pub(super) fn select_hatch_replacement_species(&mut self, species_id: &str) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };
        let GamePhase::HatcheryManagement(state) = &self.phase else {
            self.last_error = Some(
                data.ui_text
                    .hatchery_management
                    .replacement_phase_error
                    .clone(),
            );
            return;
        };
        let mut next = HatcheryManagementState::with_scroll(
            state.selected_egg_id.clone(),
            &data.ui_text.hatchery_management.replacement_target_prompt,
            state.inventory_scroll,
        );
        next.selected_replacement_species_id = Some(species_id.to_owned());
        self.phase = GamePhase::HatcheryManagement(next);
        self.last_error = None;
    }

    pub(super) fn select_hatch_replacement(
        &mut self,
        egg_id: &str,
        species_id: &str,
        monster_id: &str,
    ) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };
        let GamePhase::HatcheryManagement(state) = &self.phase else {
            self.last_error = Some(
                data.ui_text
                    .hatchery_management
                    .replacement_phase_error
                    .clone(),
            );
            return;
        };
        if state.selected_egg_id.as_deref() != Some(egg_id) {
            self.last_error = Some(
                data.ui_text
                    .hatchery_management
                    .replacement_selection_error
                    .clone(),
            );
            return;
        }
        let next = HatcheryManagementState::with_scroll(
            Some(egg_id.to_owned()),
            &data
                .ui_text
                .hatchery_management
                .replacement_selected_message,
            state.inventory_scroll,
        )
        .with_replacement(
            species_id.to_owned(),
            monster_id.to_owned(),
            &data
                .ui_text
                .hatchery_management
                .replacement_selected_message,
        );
        self.phase = GamePhase::HatcheryManagement(next);
        self.last_error = None;
    }

    pub(super) fn replace_monster_with_egg_with_reveal(
        &mut self,
        egg_id: &str,
        species_id_override: Option<&str>,
        replacement_monster_id: &str,
    ) {
        let inventory_scroll = match &self.phase {
            GamePhase::HatcheryManagement(state) => state.inventory_scroll,
            _ => 0,
        };
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };
        let Some(game_state) = self.game_state.as_mut() else {
            self.last_error = Some("No campaign is active.".to_owned());
            return;
        };

        let Some(egg_snapshot) = game_state
            .egg_inventory
            .iter()
            .find(|egg| egg.id == egg_id)
            .cloned()
        else {
            self.last_error = Some(format!("Unknown egg id '{egg_id}'."));
            return;
        };
        let existing_monster_ids = game_state
            .monsters
            .iter()
            .map(|monster| monster.id.clone())
            .collect::<HashSet<_>>();

        match replace_monster_with_selected_egg(
            data,
            game_state,
            egg_id,
            species_id_override,
            replacement_monster_id,
        ) {
            Ok(_) => {
                let monster_id = game_state
                    .monsters
                    .iter()
                    .rev()
                    .find(|monster| !existing_monster_ids.contains(&monster.id))
                    .or_else(|| game_state.monsters.last())
                    .map(|monster| monster.id.clone());

                let Some(monster_id) = monster_id else {
                    self.last_error = Some(
                        "Replacement completed, but the new companion could not be identified."
                            .to_owned(),
                    );
                    return;
                };

                self.phase = GamePhase::HatchReveal(HatchRevealState::new(
                    egg_snapshot,
                    monster_id,
                    self.now_seconds,
                    HatchRevealReturn::HatcheryManagement { inventory_scroll },
                ));
                self.last_error = None;
                self.autosave_game_state();
            }
            Err(message) => {
                self.last_error = Some(message);
            }
        }
    }

    pub(super) fn continue_after_hatch(&mut self) {
        let return_to = match &self.phase {
            GamePhase::HatchReveal(hatch_state) => hatch_state.return_to.clone(),
            _ => return,
        };

        match return_to {
            HatchRevealReturn::HatcheryManagement { inventory_scroll } => {
                let selected_egg_id = self
                    .game_state
                    .as_ref()
                    .and_then(|state| state.egg_inventory.first().map(|egg| egg.id.clone()));
                self.phase = GamePhase::HatcheryManagement(HatcheryManagementState::with_scroll(
                    selected_egg_id,
                    "Hatch complete",
                    inventory_scroll,
                ));
            }
            HatchRevealReturn::OpeningChapter { next_step } => {
                self.phase = GamePhase::OpeningChapter(OpeningChapterState::new(next_step));
            }
        }
        self.last_error = None;
    }
}
