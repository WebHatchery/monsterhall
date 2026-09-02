//! Packaged-executable release smoke flow.
//!
//! This is intentionally driven through `UiAction`: it verifies the same
//! coordinator paths used by visible buttons while allowing the release script
//! to run deterministically without brittle screen-coordinate automation.

use super::*;

impl Game {
    pub fn run_release_smoke(&mut self, stage: &str) -> Result<(), String> {
        self.update_phase();
        match stage {
            "fresh" => self.run_fresh_release_smoke(),
            "resume" => self.run_resume_release_smoke(),
            "quit_after_autosave" => self.run_quit_after_autosave_smoke(),
            "verify_quit" => self.run_verify_quit_smoke(),
            "positive_ending" => self.run_positive_ending_release_smoke(),
            "verify_positive_ending" => self.run_verify_positive_ending_smoke(),
            _ => Err(format!("Unknown release smoke stage '{stage}'.")),
        }
    }

    fn run_fresh_release_smoke(&mut self) -> Result<(), String> {
        self.apply_action(UiAction::StartNewGame);
        self.require_no_error("start a new campaign")?;

        for _ in 0..24 {
            match &self.phase {
                GamePhase::OpeningChapter(state) => match state.step {
                    OpeningChapterStep::BuildRoom => self.apply_action(UiAction::BuildOpeningRoom),
                    OpeningChapterStep::FirstClient => {
                        self.apply_action(UiAction::ResolveOpeningClient)
                    }
                    OpeningChapterStep::Complete => break,
                    _ => self.apply_action(UiAction::ContinueOpening),
                },
                GamePhase::HatchReveal(_) => self.apply_action(UiAction::ContinueAfterHatch),
                _ => break,
            }
            self.require_no_error("complete the opening")?;
        }

        let (monster_id, room_id, opening_complete, first_hatch) = {
            let state = self
                .game_state
                .as_ref()
                .ok_or_else(|| "Opening did not leave an active campaign.".to_owned())?;
            (
                state
                    .monsters
                    .first()
                    .map(|monster| monster.id.clone())
                    .ok_or_else(|| "Opening did not hatch its first companion.".to_owned())?,
                state
                    .town
                    .unlocked_room_ids
                    .first()
                    .cloned()
                    .ok_or_else(|| "Opening did not unlock its first room.".to_owned())?,
                state.story_progress.opening_step == OpeningChapterStep::Complete,
                state.story_progress.first_companion_hatched,
            )
        };
        if !opening_complete || !first_hatch {
            return Err("Opening completion flags were not persisted in runtime state.".to_owned());
        }

        self.apply_action(UiAction::OpenGuildHallManagement);
        self.require_no_error("open the visible guild assignment screen")?;
        self.apply_action(UiAction::AssignMonsterToRoom(monster_id, room_id));
        self.require_no_error("assign the first companion through the action layer")?;

        let day_before = self
            .game_state
            .as_ref()
            .map(|state| state.current_day)
            .ok_or_else(|| "Campaign disappeared before ending the day.".to_owned())?;
        self.apply_action(UiAction::ResolveDay);
        self.require_no_error("end the first day")?;
        if !matches!(self.phase, GamePhase::DayResults(_)) {
            return Err("End Day did not open the day-results screen.".to_owned());
        }
        let day_after = self
            .game_state
            .as_ref()
            .map(|state| state.current_day)
            .ok_or_else(|| "Campaign disappeared after ending the day.".to_owned())?;
        if day_after != day_before.saturating_add(1) {
            return Err(format!(
                "End Day advanced from {day_before} to {day_after}, expected one day."
            ));
        }

        self.apply_action(UiAction::ContinueAfterResults);
        self.apply_action(UiAction::OpenSettings);
        if !self.is_settings_open {
            return Err("Settings action did not open the settings screen.".to_owned());
        }
        let alternate_resolution = {
            let current = self
                .app_settings
                .as_ref()
                .map(|settings| settings.resolution_id.as_str())
                .ok_or_else(|| "Settings state was not initialized.".to_owned())?;
            self.data
                .as_ref()
                .and_then(|data| {
                    data.config
                        .display
                        .available_resolutions
                        .iter()
                        .find(|resolution| resolution.id != current)
                        .map(|resolution| resolution.id.clone())
                })
                .ok_or_else(|| "No alternate display resolution is configured.".to_owned())?
        };
        self.apply_action(UiAction::SetResolution(alternate_resolution.clone()));
        self.require_no_error("change display resolution")?;
        self.apply_action(UiAction::ToggleFullscreen(true));
        self.require_no_error("enter fullscreen mode")?;
        self.apply_action(UiAction::ToggleFullscreen(false));
        self.require_no_error("return to windowed mode")?;
        let settings = self
            .app_settings
            .as_ref()
            .ok_or_else(|| "Display settings disappeared after changing mode.".to_owned())?;
        if settings.resolution_id != alternate_resolution || settings.fullscreen {
            return Err("Display mode changes were not retained in settings state.".to_owned());
        }
        self.apply_action(UiAction::CloseSettings);
        self.apply_action(UiAction::SaveGame);
        self.require_no_error("manually save the campaign")?;
        self.apply_action(UiAction::ReturnToMainMenu);
        self.require_no_error("save and return to the main menu")?;
        if !matches!(self.phase, GamePhase::MainMenu(_)) {
            return Err("Return to Main Menu did not reach the menu.".to_owned());
        }
        Ok(())
    }

    fn run_resume_release_smoke(&mut self) -> Result<(), String> {
        self.apply_action(UiAction::ContinueGame);
        self.require_no_error("continue the packaged campaign")?;
        let state = self
            .game_state
            .as_ref()
            .ok_or_else(|| "Continue did not restore an active campaign.".to_owned())?;
        if state.current_day < 2
            || state.story_progress.opening_step != OpeningChapterStep::Complete
            || !state.story_progress.first_companion_hatched
        {
            return Err(format!(
                "Continued campaign lost smoke progress (day {}, opening {:?}, hatched {}).",
                state.current_day,
                state.story_progress.opening_step,
                state.story_progress.first_companion_hatched
            ));
        }
        if !matches!(self.phase, GamePhase::TownOverview(_)) {
            return Err("Continue did not return the finished opening to town.".to_owned());
        }

        self.apply_action(UiAction::OpenSettings);
        if !self.is_settings_open {
            return Err("Settings could not be reopened after Continue.".to_owned());
        }
        let resolution_ids = self
            .data
            .as_ref()
            .map(|data| {
                data.config
                    .display
                    .available_resolutions
                    .iter()
                    .map(|resolution| resolution.id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let settings = self
            .app_settings
            .as_ref()
            .ok_or_else(|| "Continued process did not load display settings.".to_owned())?;
        if settings.fullscreen
            || settings.resolution_width == 0
            || settings.resolution_height == 0
            || !resolution_ids.contains(&settings.resolution_id)
        {
            return Err("Continued process did not restore a valid windowed mode.".to_owned());
        }
        for resolution_id in resolution_ids {
            self.apply_action(UiAction::SetResolution(resolution_id));
            self.require_no_error("cycle a configured display resolution")?;
        }
        self.apply_action(UiAction::CloseSettings);
        self.apply_action(UiAction::ReturnToMainMenu);
        self.require_no_error("exit the resumed campaign to the menu")?;
        Ok(())
    }

    fn run_quit_after_autosave_smoke(&mut self) -> Result<(), String> {
        self.apply_action(UiAction::ContinueGame);
        self.require_no_error("continue before the autosave quit check")?;
        let day_before = self
            .game_state
            .as_ref()
            .map(|state| state.current_day)
            .ok_or_else(|| "Quit check did not load a campaign.".to_owned())?;
        self.apply_action(UiAction::ResolveDay);
        self.require_no_error("resolve and autosave before quitting")?;
        let day_after = self
            .game_state
            .as_ref()
            .map(|state| state.current_day)
            .ok_or_else(|| "Campaign disappeared after autosave.".to_owned())?;
        if day_after != day_before.saturating_add(1) {
            return Err("Autosave quit check did not advance exactly one day.".to_owned());
        }
        self.apply_action(UiAction::QuitGame);
        Ok(())
    }

    fn run_verify_quit_smoke(&mut self) -> Result<(), String> {
        self.apply_action(UiAction::ContinueGame);
        self.require_no_error("reload after quitting immediately after autosave")?;
        let day = self
            .game_state
            .as_ref()
            .map(|state| state.current_day)
            .ok_or_else(|| "Post-quit verification did not load a campaign.".to_owned())?;
        if day < 3 {
            return Err(format!(
                "Post-quit Continue restored day {day}; expected the autosaved day."
            ));
        }
        self.apply_action(UiAction::ReturnToMainMenu);
        self.require_no_error("return to menu after post-quit verification")
    }

    fn run_positive_ending_release_smoke(&mut self) -> Result<(), String> {
        self.apply_action(UiAction::ContinueGame);
        self.require_no_error("continue before the positive-ending check")?;
        let final_milestone = self
            .data
            .as_ref()
            .and_then(|data| {
                data.debt_milestones
                    .milestones
                    .iter()
                    .find(|milestone| milestone.id == "founders_due_7")
            })
            .cloned()
            .ok_or_else(|| "Final debt milestone is missing.".to_owned())?;
        let state = self
            .game_state
            .as_mut()
            .ok_or_else(|| "Positive-ending check has no campaign.".to_owned())?;
        state.current_day = 217;
        state
            .town
            .floor_surveys
            .push(crate::state::FloorSurveyState {
                floor_id: "crown_of_the_worldroot".to_owned(),
                surveys: 1,
            });
        state.story_progress.completed_contract_template_ids = vec![
            "crown_opening_audience".to_owned(),
            "fourfold_anchor_protocol".to_owned(),
        ];
        state.resources.gold = final_milestone.amount_due;
        state.debt = Some(crate::state::DebtState {
            active_milestone_id: final_milestone.id,
            current_balance_due: final_milestone.amount_due,
            days_until_due: 1,
            ..crate::state::DebtState::default()
        });

        self.apply_action(UiAction::PayDebtNow);
        self.require_no_error("pay the final debt and complete the campaign")?;
        if !matches!(self.phase, GamePhase::CampaignEnding) {
            return Err("Final payment did not open the positive ending.".to_owned());
        }
        self.apply_action(UiAction::OpenCredits);
        if !matches!(self.phase, GamePhase::Credits) {
            return Err("Ending Credits did not open the credits screen.".to_owned());
        }
        self.apply_action(UiAction::ReturnToEnding);
        self.apply_action(UiAction::ContinueTheHall);
        if !matches!(self.phase, GamePhase::TownOverview(_)) {
            return Err("Continue the Hall did not return to town.".to_owned());
        }

        let (log_count, reward_count, day_before) = self
            .game_state
            .as_ref()
            .map(|state| {
                (
                    state
                        .event_log
                        .iter()
                        .filter(|line| line.contains("Hall Beyond the Crown"))
                        .count(),
                    state
                        .town
                        .discovered_relic_ids
                        .iter()
                        .filter(|id| id.as_str() == "crown_seed")
                        .count(),
                    state.current_day,
                )
            })
            .ok_or_else(|| "Completed campaign disappeared.".to_owned())?;
        self.apply_action(UiAction::ResolveDay);
        self.require_no_error("continue one day after the positive ending")?;
        let state = self
            .game_state
            .as_ref()
            .ok_or_else(|| "Post-ending day lost the campaign.".to_owned())?;
        if state.current_day != day_before.saturating_add(1)
            || state
                .event_log
                .iter()
                .filter(|line| line.contains("Hall Beyond the Crown"))
                .count()
                != log_count
            || state
                .town
                .discovered_relic_ids
                .iter()
                .filter(|id| id.as_str() == "crown_seed")
                .count()
                != reward_count
        {
            return Err("Continued play replayed or damaged the positive ending.".to_owned());
        }
        self.apply_action(UiAction::ReturnToMainMenu);
        self.require_no_error("save the completed campaign at the main menu")
    }

    fn run_verify_positive_ending_smoke(&mut self) -> Result<(), String> {
        self.apply_action(UiAction::ContinueGame);
        self.require_no_error("reload the completed campaign")?;
        if !matches!(self.phase, GamePhase::TownOverview(_))
            || self
                .game_state
                .as_ref()
                .and_then(|state| state.campaign_completion.as_ref())
                .is_none()
        {
            return Err("Completed save did not reload into continued play.".to_owned());
        }
        self.apply_action(UiAction::ReturnToMainMenu);
        let GamePhase::MainMenu(menu) = &self.phase else {
            return Err("Completed campaign did not return to the main menu.".to_owned());
        };
        if !menu.campaign_complete {
            return Err("Main menu did not mark the save Campaign Complete.".to_owned());
        }
        Ok(())
    }

    fn require_no_error(&self, action: &str) -> Result<(), String> {
        match &self.last_error {
            Some(message) => Err(format!("Could not {action}: {message}")),
            None => Ok(()),
        }
    }
}
