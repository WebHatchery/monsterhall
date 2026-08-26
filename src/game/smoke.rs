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
            _ => Err(format!(
                "Unknown release smoke stage '{stage}'; expected fresh or resume."
            )),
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
        self.persist_settings();
        self.require_no_error("save settings")?;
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
        self.apply_action(UiAction::CloseSettings);
        self.apply_action(UiAction::ReturnToMainMenu);
        self.require_no_error("exit the resumed campaign to the menu")?;
        Ok(())
    }

    fn require_no_error(&self, action: &str) -> Result<(), String> {
        match &self.last_error {
            Some(message) => Err(format!("Could not {action}: {message}")),
            None => Ok(()),
        }
    }
}
