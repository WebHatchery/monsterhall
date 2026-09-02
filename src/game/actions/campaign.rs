//! Campaign lifecycle, persistence, and day-resolution actions.

use super::*;

impl Game {
    pub(super) fn start_new_game(&mut self) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };

        const REPLACE_SAVE_CONFIRMATION: &str = "A saved campaign exists. Click New Campaign again to permanently replace it, or click Continue Campaign to keep it.";
        if save_exists(self.save_identifier())
            && self.pending_confirmation != Some(PendingConfirmation::ReplaceSave)
        {
            self.phase = GamePhase::MainMenu(self.main_menu_state());
            self.last_error = Some(REPLACE_SAVE_CONFIRMATION.to_owned());
            self.pending_confirmation = Some(PendingConfirmation::ReplaceSave);
            return;
        }
        self.pending_confirmation = None;

        let game_state = create_new_game_state(data);
        let save_data = SaveData::new(data.config.save_version, game_state.clone());

        if let Err(message) = save_game(self.save_identifier(), &save_data) {
            self.last_error = Some(message);
            return;
        }

        self.game_state = Some(game_state);
        self.phase = GamePhase::OpeningChapter(OpeningChapterState::new(OpeningChapterStep::Camp));
        self.last_error = None;
    }

    pub(super) fn continue_game(&mut self) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };

        match load_compatible_save_data(self.save_identifier(), data.config.save_version) {
            Ok((save_data, load_status)) => {
                let opening_step = save_data.game_state.story_progress.opening_step;
                let first_client_completed =
                    save_data.game_state.story_progress.first_client_completed;
                let mut loaded_game_state = save_data.game_state;
                // Before validating, not after: a save from before these fields
                // existed is structurally valid and functionally dead, so the
                // reference check would wave it through unrepaired.
                reconcile_game_state_after_load(data, &mut loaded_game_state);
                if let Err(message) = validate_game_state_references(data, &loaded_game_state) {
                    self.last_error = Some(format!("Save data is no longer compatible: {message}"));
                    return;
                }
                self.game_state = Some(loaded_game_state.clone());
                self.phase = if first_client_completed {
                    GamePhase::TownOverview(TownOverviewState::new("Campaign loaded from save"))
                } else {
                    GamePhase::OpeningChapter(OpeningChapterState::new(opening_step))
                };
                self.last_error = if load_status.migrated_schema {
                    let migrated_save = SaveData::new(data.config.save_version, loaded_game_state);
                    match save_game(self.save_identifier(), &migrated_save) {
                        Ok(()) => Some(format!(
                            "Older save migrated to version {} and loaded.",
                            data.config.save_version
                        )),
                        Err(message) => Some(format!(
                            "Save loaded, but failed to persist migrated version: {}",
                            message
                        )),
                    }
                } else if load_status.recovered_backup {
                    Some("The main save was damaged. Monsterhall restored the last valid backup and loaded it.".to_owned())
                } else if load_status.imported_legacy_file {
                    Some("Existing campaign moved to your Windows app-data folder and loaded. The original file was retained.".to_owned())
                } else {
                    None
                };
            }
            Err(message) => {
                let version_message = peek_save_version(self.save_identifier()).ok().flatten().map(
                    |saved_version| {
                        format!(
                            "Save version {} is newer than supported save version {}. Start a new campaign for this build.",
                            saved_version, data.config.save_version
                        )
                    },
                );
                self.last_error = Some(version_message.unwrap_or(message));
            }
        }
    }

    pub(super) fn persist_game_state(&mut self) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };

        let Some(game_state) = self.game_state.clone() else {
            self.last_error = Some("No campaign is active.".to_owned());
            return;
        };

        let save_data = SaveData::new(data.config.save_version, game_state);
        match save_game(self.save_identifier(), &save_data) {
            Ok(()) => {
                self.last_error = None;
                self.settings_status = Some("Campaign saved.".to_owned());
                self.apply_phase_status("Campaign saved");
            }
            Err(message) => {
                self.settings_status = Some("Save failed.".to_owned());
                self.last_error = Some(message);
            }
        }
    }

    /// Leaves a running campaign for the main menu.
    ///
    /// Saves on the way out — a player who walks out of a campaign through a
    /// settings panel is not asking to throw the day away, and there is no
    /// confirmation prompt in front of this.
    pub(super) fn return_to_main_menu(&mut self) {
        self.persist_game_state();
        if self.last_error.is_some() {
            return;
        }

        self.is_settings_open = false;
        self.settings_status = None;
        self.phase = GamePhase::MainMenu(self.main_menu_state());
    }

    pub(super) fn autosave_game_state(&mut self) {
        let Some(data) = self.data.as_ref() else {
            return;
        };
        if !data.config.persistence.autosave_enabled {
            return;
        }

        let Some(game_state) = self.game_state.clone() else {
            return;
        };

        let save_data = SaveData::new(data.config.save_version, game_state);
        if let Err(message) = save_game(self.save_identifier(), &save_data) {
            self.last_error = Some(message);
        }
    }

    pub(super) fn resolve_active_day(&mut self) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };

        let Some(game_state) = &mut self.game_state else {
            self.last_error = Some("No campaign is active.".to_owned());
            return;
        };

        if let Some(failure) = &game_state.campaign_failure {
            self.last_error = Some(failure.reason.clone());
            return;
        }

        if game_state.monsters.is_empty() {
            self.last_error = Some(
                "Hatch a monster companion before ending the day. A campaign cannot progress with an empty roster."
                    .to_owned(),
            );
            return;
        }

        let summary = resolve_day(data, game_state);
        let completion_day = summary.resolved_day;
        let completed = try_complete_campaign(game_state, completion_day);
        self.phase = if completed {
            GamePhase::CampaignEnding
        } else {
            GamePhase::DayResults(DayResultsState::new(summary))
        };
        self.last_error = None;
        self.autosave_game_state();
    }

    pub(super) fn quit_game(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::process::exit(0);
        }

        #[cfg(target_arch = "wasm32")]
        {
            self.is_settings_open = false;
            self.last_error = Some(
                "Quit Game is not available in browser builds. Close the tab instead.".to_owned(),
            );
        }
    }

    pub(crate) fn with_game_state<F>(&mut self, apply: F)
    where
        F: FnOnce(&mut GameState, &GameData) -> Result<(), String>,
    {
        let Some(data) = self.data.as_ref() else {
            self.last_error = Some("Game data is not available.".to_owned());
            return;
        };
        let Some(game_state) = &mut self.game_state else {
            self.last_error = Some("No campaign is active.".to_owned());
            return;
        };

        match apply(game_state, data) {
            Ok(()) => {
                self.last_error = None;
                match &self.phase {
                    GamePhase::TownOverview(state) => {
                        self.phase = GamePhase::TownOverview(TownOverviewState::with_roster_page(
                            "Assignments updated",
                            state.roster_page,
                        ));
                    }
                    GamePhase::TownManagement(town_state) => {
                        self.phase = GamePhase::TownManagement(TownManagementState::with_group(
                            town_state.selected_building_id.clone(),
                            town_state.selected_group_id.clone(),
                            "Town plan updated",
                        ));
                    }
                    GamePhase::ContractDesk(guest_state) => {
                        let selected_request_id = guest_state
                            .selected_request_id
                            .clone()
                            .filter(|request_id| {
                                self.game_state.as_ref().is_some_and(|state| {
                                    state
                                        .active_contracts
                                        .iter()
                                        .any(|request| request.request_id == *request_id)
                                })
                            })
                            .or_else(|| {
                                self.game_state.as_ref().and_then(|state| {
                                    state
                                        .active_contracts
                                        .first()
                                        .map(|request| request.request_id.clone())
                                })
                            });
                        let roster_page = match &self.phase {
                            GamePhase::ContractDesk(state) => state.roster_page,
                            _ => 0,
                        };
                        self.phase = GamePhase::ContractDesk(ContractDeskState::with_roster_page(
                            selected_request_id,
                            "Contract assignments updated",
                            roster_page,
                        ));
                    }
                    GamePhase::HatcheryManagement(_) => {
                        let (selected_egg_id, inventory_scroll) = match &self.phase {
                            GamePhase::HatcheryManagement(state) => {
                                (state.selected_egg_id.clone(), state.inventory_scroll)
                            }
                            _ => (None, 0),
                        };
                        let selected_egg_id = selected_egg_id
                            .filter(|egg_id| {
                                self.game_state.as_ref().is_some_and(|state| {
                                    state.egg_inventory.iter().any(|egg| egg.id == *egg_id)
                                })
                            })
                            .or_else(|| {
                                self.game_state.as_ref().and_then(|state| {
                                    state.egg_inventory.first().map(|egg| egg.id.clone())
                                })
                            });
                        self.phase =
                            GamePhase::HatcheryManagement(HatcheryManagementState::with_scroll(
                                selected_egg_id,
                                "Hatchery workflow updated",
                                inventory_scroll,
                            ));
                    }
                    GamePhase::Journal(state) => {
                        self.phase = GamePhase::Journal(JournalState::new(
                            state.event_log_scroll,
                            state.relic_archive_page,
                        ));
                    }
                    GamePhase::GuildHallManagement(guild_jobs_state) => {
                        self.phase = GamePhase::GuildHallManagement(
                            GuildHallManagementState::with_roster_page(
                                guild_jobs_state.selected_room_id.clone(),
                                "Guild assignments updated",
                                guild_jobs_state.roster_page,
                            ),
                        );
                    }
                    GamePhase::ExpeditionPlanning(expedition_state) => {
                        self.phase = GamePhase::ExpeditionPlanning(
                            ExpeditionPlanningState::with_roster_page(
                                expedition_state.selected_floor_id.clone(),
                                expedition_state.selected_mission_id.clone(),
                                expedition_state.priority.clone(),
                                "Expedition team updated",
                                expedition_state.roster_page,
                            ),
                        );
                    }
                    _ => {}
                }
                self.finish_campaign_if_ready();
                self.autosave_game_state();
            }
            Err(message) => {
                self.last_error = Some(message);
            }
        }
    }

    fn finish_campaign_if_ready(&mut self) -> bool {
        let Some(game_state) = self.game_state.as_mut() else {
            return false;
        };
        let completion_day = game_state.current_day;
        let completed = try_complete_campaign(game_state, completion_day);
        if completed {
            self.phase = GamePhase::CampaignEnding;
        }
        completed
    }

    pub(crate) fn main_menu_state(&self) -> MainMenuState {
        let has_save_file = save_exists(self.save_identifier());
        let campaign_complete = self
            .game_state
            .as_ref()
            .is_some_and(|state| state.campaign_completion.is_some())
            || (has_save_file
                && self.data.as_ref().is_some_and(|data| {
                    load_compatible_save_data(self.save_identifier(), data.config.save_version)
                        .ok()
                        .is_some_and(|(save, _)| save.game_state.campaign_completion.is_some())
                }));
        MainMenuState::with_campaign_status(has_save_file, campaign_complete)
    }
}
