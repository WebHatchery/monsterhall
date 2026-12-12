//! Internal navigation module.

use std::collections::HashSet;

use crate::state::{HatchRevealReturn, HatchRevealState};
use crate::ui::view_models::fill_template;

use super::*;

impl Game {
    pub(super) fn open_guild_hall_management(&mut self, room_override: Option<String>) {
        let Some(game_state) = self.game_state.as_ref() else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_campaign_active_message.clone());
            return;
        };

        let selected_room_id = room_override
            .or_else(|| match &self.phase {
                GamePhase::GuildHallManagement(state) => Some(state.selected_room_id.clone()),
                _ => None,
            })
            .or_else(|| game_state.town.unlocked_room_ids.first().cloned());

        let Some(selected_room_id) = selected_room_id else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_guild_rooms_message.clone());
            return;
        };

        let roster_page = match &self.phase {
            GamePhase::GuildHallManagement(state) => state.roster_page,
            _ => 0,
        };
        let status_message = self
            .data
            .as_ref()
            .map(|data| data.ui_text.game_flow.room_plan_ready_message.clone())
            .unwrap_or_default();
        self.phase = GamePhase::GuildHallManagement(GuildHallManagementState::with_roster_page(
            selected_room_id,
            &status_message,
            roster_page,
        ));
        self.last_error = None;
    }

    pub(super) fn advance_opening_chapter(&mut self) {
        let Some(current_step) = self
            .game_state
            .as_ref()
            .map(|state| state.story_progress.opening_step)
        else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_campaign_active_message.clone());
            return;
        };

        let hatch_reveal_seed = if current_step == OpeningChapterStep::Hatch {
            self.game_state.as_ref().map(|state| {
                let egg_snapshot = state.egg_inventory.first().cloned();
                let existing_monster_ids = state
                    .monsters
                    .iter()
                    .map(|monster| monster.id.clone())
                    .collect::<HashSet<_>>();
                (egg_snapshot, existing_monster_ids)
            })
        } else {
            None
        };

        self.with_game_state(|game_state, data| advance_opening_step(data, game_state));

        if self.last_error.is_none() {
            let next_step = self
                .game_state
                .as_ref()
                .map(|state| state.story_progress.opening_step)
                .unwrap_or(current_step);
            if let Some((Some(egg_snapshot), existing_monster_ids)) = hatch_reveal_seed {
                let monster_id = self.game_state.as_ref().and_then(|state| {
                    state
                        .monsters
                        .iter()
                        .rev()
                        .find(|monster| !existing_monster_ids.contains(&monster.id))
                        .or_else(|| state.monsters.last())
                        .map(|monster| monster.id.clone())
                });
                if let Some(monster_id) = monster_id {
                    self.phase = GamePhase::HatchReveal(HatchRevealState::new(
                        egg_snapshot,
                        monster_id,
                        self.now_seconds,
                        HatchRevealReturn::OpeningChapter { next_step },
                    ));
                    return;
                }
            }
            self.phase = if next_step == OpeningChapterStep::Complete {
                let status = self
                    .game_state
                    .as_ref()
                    .map(|state| debt_intro_status(self.data.as_ref().expect("game data"), state))
                    .unwrap_or_else(|| {
                        self.data
                            .as_ref()
                            .expect("game data")
                            .story_events
                            .debt_intro_without_debt
                            .clone()
                    });
                GamePhase::TownOverview(TownOverviewState::new(&status))
            } else {
                GamePhase::OpeningChapter(OpeningChapterState::new(next_step))
            };
        }
    }

    pub(super) fn build_opening_room(&mut self) {
        self.with_game_state(|game_state, data| build_first_room(data, game_state));

        if self.last_error.is_none() {
            let step = self
                .game_state
                .as_ref()
                .map(|state| state.story_progress.opening_step)
                .unwrap_or(OpeningChapterStep::BuildRoom);
            self.phase = GamePhase::OpeningChapter(OpeningChapterState::new(step));
        }
    }

    pub(super) fn resolve_opening_client(&mut self) {
        self.with_game_state(|game_state, data| resolve_first_client(data, game_state));
        if self.last_error.is_none() {
            self.with_game_state(|game_state, data| initialize_first_debt(data, game_state));
        }
        if self.last_error.is_none() {
            self.with_game_state(|game_state, data| {
                refresh_contracts(data, game_state).map(|_| ())
            });
        }

        if self.last_error.is_none() {
            let status = self
                .game_state
                .as_ref()
                .map(|state| debt_intro_status(self.data.as_ref().expect("game data"), state))
                .unwrap_or_else(|| {
                    self.data
                        .as_ref()
                        .expect("game data")
                        .story_events
                        .debt_intro_without_debt
                        .clone()
                });
            self.phase = GamePhase::TownOverview(TownOverviewState::new(&status));
        }
    }

    pub(super) fn open_town_management(&mut self, building_override: Option<String>) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = None;
            return;
        };

        let selected_building_id = building_override
            .or_else(|| match &self.phase {
                GamePhase::TownManagement(state) => Some(state.selected_building_id.clone()),
                _ => None,
            })
            .or_else(|| {
                data.buildings
                    .buildings
                    .first()
                    .map(|building| building.id.clone())
            });

        let Some(selected_building_id) = selected_building_id else {
            self.last_error = Some(data.ui_text.game_flow.no_buildings_message.clone());
            return;
        };

        let selected_group_id = match &self.phase {
            GamePhase::TownManagement(state) => state.selected_group_id.clone(),
            _ => town_building_group_id(
                data.buildings
                    .buildings
                    .iter()
                    .find(|building| building.id == selected_building_id)
                    .map(|building| building.category.as_str())
                    .unwrap_or(""),
            )
            .to_owned(),
        };

        self.phase = GamePhase::TownManagement(TownManagementState::with_group(
            selected_building_id,
            selected_group_id,
            data.ui_text.game_flow.town_growth_review_message.as_str(),
        ));
        self.last_error = None;
    }

    pub(super) fn open_town_management_group(&mut self, group_id: String) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = None;
            return;
        };

        let selected_building_id = data
            .buildings
            .buildings
            .iter()
            .find(|building| town_building_group_id(&building.category) == group_id)
            .or_else(|| data.buildings.buildings.first())
            .map(|building| building.id.clone());

        let Some(selected_building_id) = selected_building_id else {
            self.last_error = Some(data.ui_text.game_flow.no_buildings_message.clone());
            return;
        };

        self.phase = GamePhase::TownManagement(TownManagementState::with_group(
            selected_building_id,
            group_id,
            data.ui_text.game_flow.town_growth_review_message.as_str(),
        ));
        self.last_error = None;
    }

    /// Moves whichever roster card grid is on screen to `page`.
    ///
    /// Both screens carry their own page, so the active phase decides which one
    /// moves. Out-of-range pages are clamped where the window is built rather
    /// than here, so a roster that shrank under the player still shows cards.
    pub(super) fn show_roster_page(&mut self, page: usize) {
        match &mut self.phase {
            GamePhase::ContractDesk(state) => state.roster_page = page,
            GamePhase::TownOverview(state) => state.roster_page = page,
            GamePhase::GuildHallManagement(state) => state.roster_page = page,
            _ => {}
        }
    }

    pub(super) fn open_contract_desk(&mut self, request_override: Option<String>) {
        let Some(game_state) = self.game_state.as_ref() else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_campaign_active_message.clone());
            return;
        };

        let selected_request_id = request_override
            .or_else(|| match &self.phase {
                GamePhase::ContractDesk(state) => state.selected_request_id.clone(),
                _ => None,
            })
            .or_else(|| {
                game_state
                    .active_contracts
                    .first()
                    .map(|request| request.request_id.clone())
            });

        let roster_page = match &self.phase {
            GamePhase::ContractDesk(state) => state.roster_page,
            _ => 0,
        };
        let status_message = self
            .data
            .as_ref()
            .map(|data| data.ui_text.game_flow.contract_desk_ready_message.clone())
            .unwrap_or_default();
        self.phase = GamePhase::ContractDesk(ContractDeskState::with_roster_page(
            selected_request_id,
            &status_message,
            roster_page,
        ));
        self.last_error = None;
    }

    pub(super) fn open_expedition_planning(
        &mut self,
        floor_override: Option<String>,
        mission_override: Option<String>,
        priority_override: Option<ExpeditionPriority>,
    ) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = None;
            return;
        };
        let Some(game_state) = self.game_state.as_ref() else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_campaign_active_message.clone());
            return;
        };

        let selected_floor_id = floor_override
            .or_else(|| match &self.phase {
                GamePhase::ExpeditionPlanning(state) => Some(state.selected_floor_id.clone()),
                _ => game_state
                    .active_expedition
                    .as_ref()
                    .map(|plan| plan.floor_id.clone()),
            })
            .or_else(|| game_state.town.unlocked_floor_ids.first().cloned());

        let Some(selected_floor_id) = selected_floor_id else {
            self.last_error = Some(data.ui_text.game_flow.no_expedition_floors_message.clone());
            return;
        };

        let Some(selected_floor) = data
            .floors
            .floors
            .iter()
            .find(|floor| floor.id == selected_floor_id)
        else {
            self.last_error = Some(fill_template(
                &data.ui_text.game_flow.unknown_floor_template,
                &[("{floor}", selected_floor_id.clone())],
            ));
            return;
        };

        let selected_mission_id = mission_override
            .or_else(|| match &self.phase {
                GamePhase::ExpeditionPlanning(state) => Some(state.selected_mission_id.clone()),
                _ => game_state
                    .active_expedition
                    .as_ref()
                    .map(|plan| plan.mission_id.clone()),
            })
            .filter(|mission_id| selected_floor.mission_ids.contains(mission_id))
            .or_else(|| selected_floor.mission_ids.first().cloned());

        let Some(selected_mission_id) = selected_mission_id else {
            self.last_error = Some(fill_template(
                &data.ui_text.game_flow.floor_no_missions_template,
                &[("{floor}", selected_floor.name.clone())],
            ));
            return;
        };

        let priority = priority_override
            .or_else(|| match &self.phase {
                GamePhase::ExpeditionPlanning(state) => Some(state.priority.clone()),
                _ => game_state
                    .active_expedition
                    .as_ref()
                    .map(|plan| plan.priority.clone()),
            })
            .unwrap_or(ExpeditionPriority::Balanced);

        // Keep an already-formed expedition in step with the plan on screen. Without this the
        // preview reflects the new floor/mission/stance while day resolution still runs the
        // values captured when the first companion was assigned.
        if let Some(game_state) = self.game_state.as_mut() {
            if game_state.active_expedition.is_some() {
                configure_expedition_plan(
                    game_state,
                    &selected_floor_id,
                    &selected_mission_id,
                    priority.clone(),
                );
            }
        }

        let previous = match &self.phase {
            GamePhase::ExpeditionPlanning(state) => state.clone(),
            _ => ExpeditionPlanningState::default(),
        };
        self.phase = GamePhase::ExpeditionPlanning(ExpeditionPlanningState {
            reveal_selection: previous.selected_floor_id != selected_floor_id,
            selected_floor_id,
            selected_mission_id,
            priority,
            status_message: data.ui_text.game_flow.plan_expedition_message.clone(),
            view: crate::state::ExpeditionView::Route,
            ..previous
        });
        self.last_error = None;
    }

    pub(super) fn open_hatchery_management(&mut self, egg_override: Option<String>) {
        let Some(game_state) = self.game_state.as_ref() else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_campaign_active_message.clone());
            return;
        };

        let inventory_scroll = match &self.phase {
            GamePhase::HatcheryManagement(state) => state.inventory_scroll,
            _ => 0,
        };
        let selected_egg_id = egg_override
            .or_else(|| match &self.phase {
                GamePhase::HatcheryManagement(state) => state.selected_egg_id.clone(),
                _ => None,
            })
            .filter(|egg_id| game_state.egg_inventory.iter().any(|egg| egg.id == *egg_id))
            .or_else(|| game_state.egg_inventory.first().map(|egg| egg.id.clone()));

        let status_message = self
            .data
            .as_ref()
            .map(|data| {
                data.ui_text
                    .game_flow
                    .hatchery_inventory_review_message
                    .clone()
            })
            .unwrap_or_default();
        self.phase = GamePhase::HatcheryManagement(HatcheryManagementState::with_scroll(
            selected_egg_id,
            &status_message,
            inventory_scroll,
        ));
        self.last_error = None;
    }

    pub(super) fn open_journal(&mut self, scroll_override: Option<usize>) {
        let Some(game_state) = self.game_state.as_ref() else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_campaign_active_message.clone());
            return;
        };

        let max_scroll = game_state.event_log.len().saturating_sub(12);
        let event_log_scroll = scroll_override
            .or(match &self.phase {
                GamePhase::Journal(state) => Some(state.event_log_scroll),
                _ => None,
            })
            .unwrap_or(0)
            .min(max_scroll);
        let relic_archive_page = match &self.phase {
            GamePhase::Journal(state) => state.relic_archive_page,
            _ => 0,
        };

        self.phase = GamePhase::Journal(JournalState::new(event_log_scroll, relic_archive_page));
        self.last_error = None;
    }

    pub(super) fn open_monster_profile(&mut self, monster_id: &str) {
        let Some(game_state) = self.game_state.as_ref() else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.no_campaign_active_message.clone());
            return;
        };

        let Some(monster) = game_state
            .monsters
            .iter()
            .find(|monster| monster.id == monster_id)
        else {
            self.last_error = self.data.as_ref().map(|data| {
                fill_template(
                    &data.ui_text.game_flow.unknown_monster_template,
                    &[("{monster}", monster_id.to_owned())],
                )
            });
            return;
        };

        let status_message = self
            .data
            .as_ref()
            .map(|data| {
                fill_template(
                    &data.ui_text.game_flow.inspecting_monster_template,
                    &[("{monster}", monster.name.clone())],
                )
            })
            .unwrap_or_default();
        self.phase = GamePhase::MonsterProfile(MonsterProfileState::new(
            monster.id.clone(),
            &status_message,
        ));
        self.last_error = None;
    }

    pub(super) fn apply_phase_status(&mut self, status_message: &str) {
        self.phase = match &self.phase {
            GamePhase::Loading(state) => GamePhase::Loading(state.clone()),
            GamePhase::MainMenu(state) => GamePhase::MainMenu(state.clone()),
            GamePhase::OpeningChapter(state) => GamePhase::OpeningChapter(state.clone()),
            GamePhase::TownOverview(state) => GamePhase::TownOverview(
                TownOverviewState::with_roster_page(status_message, state.roster_page),
            ),
            GamePhase::MonsterProfile(state) => GamePhase::MonsterProfile(
                MonsterProfileState::new(state.selected_monster_id.clone(), status_message),
            ),
            GamePhase::TownManagement(state) => {
                GamePhase::TownManagement(TownManagementState::with_group(
                    state.selected_building_id.clone(),
                    state.selected_group_id.clone(),
                    status_message,
                ))
            }
            GamePhase::ContractDesk(state) => {
                GamePhase::ContractDesk(ContractDeskState::with_roster_page(
                    state.selected_request_id.clone(),
                    status_message,
                    state.roster_page,
                ))
            }
            GamePhase::HatcheryManagement(state) => {
                GamePhase::HatcheryManagement(HatcheryManagementState::with_scroll(
                    state.selected_egg_id.clone(),
                    status_message,
                    state.inventory_scroll,
                ))
            }
            GamePhase::Journal(state) => GamePhase::Journal(state.clone()),
            GamePhase::GuildHallManagement(state) => {
                GamePhase::GuildHallManagement(GuildHallManagementState::with_roster_page(
                    state.selected_room_id.clone(),
                    status_message,
                    state.roster_page,
                ))
            }
            GamePhase::ExpeditionPlanning(state) => {
                GamePhase::ExpeditionPlanning(ExpeditionPlanningState {
                    status_message: status_message.to_owned(),
                    ..state.clone()
                })
            }
            GamePhase::HatchReveal(state) => GamePhase::HatchReveal(state.clone()),
            GamePhase::DayResults(state) => GamePhase::DayResults(state.clone()),
            GamePhase::CampaignEnding => GamePhase::CampaignEnding,
            GamePhase::Credits => GamePhase::Credits,
        };
    }
}
