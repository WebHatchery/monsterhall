//! Dispatches visible UI actions to focused game-action modules.

use super::*;
use crate::ui::view_models::fill_template;

mod campaign;
mod hatching;

impl Game {
    pub(super) fn apply_action(&mut self, action: UiAction) {
        if !matches!(
            &action,
            UiAction::StartNewGame | UiAction::DeclineContract(_) | UiAction::ReleaseMonster(_)
        ) {
            self.pending_confirmation = None;
        }
        match action {
            UiAction::StartNewGame => self.start_new_game(),
            UiAction::ContinueGame => self.continue_game(),
            UiAction::ContinueOpening => self.advance_opening_chapter(),
            UiAction::BuildOpeningRoom => self.build_opening_room(),
            UiAction::ResolveOpeningClient => self.resolve_opening_client(),
            UiAction::QuitGame => self.quit_game(),
            UiAction::SaveGame => self.persist_game_state(),
            UiAction::OpenGuildHallManagement => self.open_guild_hall_management(None),
            UiAction::OpenContractDesk => self.open_contract_desk(None),
            UiAction::OpenTownManagement => self.open_town_management(None),
            UiAction::OpenHatcheryManagement => self.open_hatchery_management(None),
            UiAction::OpenJournal => self.open_journal(None),
            UiAction::ShowRelicArchivePage(page) => {
                if let GamePhase::Journal(state) = &mut self.phase {
                    state.relic_archive_page = page;
                }
            }
            UiAction::EggOutcome(i) => {
                if let GamePhase::HatcheryManagement(state) = &mut self.phase {
                    state.outcome = i;
                    self.last_error = None;
                }
            }
            UiAction::ShowHatcheryInventoryPage(page) => {
                if let (GamePhase::HatcheryManagement(state), Some(game_state)) =
                    (&mut self.phase, self.game_state.as_ref())
                {
                    let visible_rows = crate::ui::hatchery_management_layout().egg_rows_visible();
                    let max_page = game_state.egg_inventory.len().saturating_sub(visible_rows);
                    state.inventory_scroll = page.min(max_page);
                }
            }
            UiAction::ShowJournalPage(page) => {
                if let (GamePhase::Journal(state), Some(game_state)) =
                    (&mut self.phase, self.game_state.as_ref())
                {
                    let visible_rows = crate::ui::journal_visible_rows();
                    let max_page = game_state.event_log.len().saturating_sub(visible_rows);
                    state.event_log_scroll = page.min(max_page);
                }
            }
            UiAction::OpenExpeditionPlanning => self.open_expedition_planning(None, None, None),
            UiAction::OpenMonsterProfile(monster_id) => self.open_monster_profile(&monster_id),
            UiAction::SelectContractRequest(request_id) => {
                let scroll = match &self.phase {
                    GamePhase::ContractDesk(s) => s.offers,
                    _ => Default::default(),
                };
                self.open_contract_desk(Some(request_id));
                if let GamePhase::ContractDesk(s) = &mut self.phase {
                    s.offers = scroll;
                }
            }
            UiAction::PreviewCandidate(id) => {
                if let GamePhase::ContractDesk(s) = &mut self.phase {
                    self.last_error = None;
                    s.candidate_id = Some(id);
                    s.view = crate::state::ContractView::Terms;
                    s.terms = Default::default();
                }
            }
            UiAction::FilterCandidates(filter) => {
                if let GamePhase::ContractDesk(s) = &mut self.phase {
                    self.last_error = None;
                    s.filter = Some(filter);
                    s.team = Default::default();
                    s.terms = Default::default();
                    s.candidate_id = None;
                }
            }
            UiAction::ContractView(view) => {
                if let GamePhase::ContractDesk(s) = &mut self.phase {
                    self.last_error = None;
                    s.view = view;
                }
            }
            UiAction::AssignMonsterToGuest(request_id, monster_id) => {
                self.with_game_state(|game_state, data| {
                    assign_monster_to_contract(data, game_state, &request_id, &monster_id)
                });
            }
            UiAction::ClearGuestAssignment(request_id) => {
                self.with_game_state(|game_state, _| {
                    clear_contract_assignment(game_state, &request_id)
                });
            }
            UiAction::DeclineContract(request_id) => {
                if self.pending_confirmation
                    != Some(PendingConfirmation::DeclineContract(request_id.clone()))
                {
                    let request_name = self
                        .game_state
                        .as_ref()
                        .and_then(|state| {
                            state
                                .active_contracts
                                .iter()
                                .find(|request| request.request_id == request_id)
                        })
                        .map(|request| {
                            self.data
                                .as_ref()
                                .and_then(|data| {
                                    data.contracts
                                        .requests
                                        .iter()
                                        .find(|t| t.id == request.template_id)
                                })
                                .map_or(request.guest_name.as_str(), |t| t.name.as_str())
                        })
                        .unwrap_or_else(|| {
                            self.data
                                .as_ref()
                                .map(|data| data.ui_text.game_flow.unknown_offer_label.as_str())
                                .unwrap_or_default()
                        });
                    self.last_error = self.data.as_ref().map(|data| {
                        fill_template(
                            &data
                                .ui_text
                                .game_flow
                                .decline_contract_confirmation_template,
                            &[("{request}", request_name.to_owned())],
                        )
                    });
                    self.pending_confirmation =
                        Some(PendingConfirmation::DeclineContract(request_id));
                    return;
                }
                self.pending_confirmation = None;
                self.with_game_state(|game_state, _| decline_contract(game_state, &request_id));
            }
            UiAction::SelectChamberEgg(egg_id) => {
                if egg_id.is_empty() {
                    if let GamePhase::HatcheryManagement(state) = &self.phase {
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
                        self.phase =
                            GamePhase::HatcheryManagement(HatcheryManagementState::with_scroll(
                                None,
                                &status_message,
                                state.inventory_scroll,
                            ));
                        self.last_error = None;
                    }
                } else {
                    self.open_hatchery_management(Some(egg_id));
                }
            }
            UiAction::SelectHatchReplacementSpecies(species_id) => {
                self.select_hatch_replacement_species(&species_id);
            }
            UiAction::SelectHatchReplacement(egg_id, species_id, monster_id) => {
                self.select_hatch_replacement(&egg_id, &species_id, &monster_id);
            }
            UiAction::ReturnToTownOverview => {
                let status = self
                    .data
                    .as_ref()
                    .map(|data| data.ui_text.game_flow.back_in_town_message.clone())
                    .unwrap_or_default();
                self.phase = GamePhase::TownOverview(TownOverviewState::new(&status));
            }
            UiAction::SelectGuildRoom(room_id) => self.open_guild_hall_management(Some(room_id)),
            UiAction::SelectTownBuilding(building_id) => {
                self.open_town_management(Some(building_id))
            }
            UiAction::SelectTownBuildingGroup(group_id) => {
                self.open_town_management_group(group_id)
            }
            UiAction::SelectExpeditionFloor(floor_id) => {
                self.open_expedition_planning(Some(floor_id), None, None)
            }
            UiAction::SelectExpeditionMission(mission_id) => {
                self.open_expedition_planning(None, Some(mission_id), None)
            }
            UiAction::ExpeditionView(view) => {
                if let GamePhase::ExpeditionPlanning(s) = &mut self.phase {
                    s.view = view;
                }
            }
            UiAction::ToggleInspection => {
                if let GamePhase::TownManagement(s) = &mut self.phase {
                    s.inspecting = !s.inspecting;
                }
            }
            UiAction::ToggleTownHelp => {
                if let GamePhase::TownOverview(town) = &mut self.phase {
                    town.help_open = !town.help_open;
                }
            }
            UiAction::ShowRosterPage(page) => self.show_roster_page(page),
            UiAction::SetExpeditionPriority(priority) => {
                self.open_expedition_planning(None, None, Some(priority))
            }
            UiAction::ReturnToMainMenu => self.return_to_main_menu(),
            UiAction::CloseSettings => {
                self.is_settings_open = false;
                self.settings_status = None;
            }
            UiAction::OpenMenu => macroquad_toolkit::menu::open(),
            UiAction::OpenSharedSettings => macroquad_toolkit::menu::open_settings(),
            UiAction::SetResolution(resolution_id) => self.update_resolution(&resolution_id),
            UiAction::AssignMonsterToRoom(monster_id, room_id) => {
                self.with_game_state(|game_state, _| {
                    assign_monster_to_room(game_state, &monster_id, &room_id)
                });
            }
            UiAction::AssignMonsterToExpedition(monster_id, floor_id) => {
                let selection: Result<(String, ExpeditionPriority), String> =
                    if let Some(data) = self.data.as_ref() {
                        match &self.phase {
                            GamePhase::ExpeditionPlanning(expedition_state) => Ok((
                                expedition_state.selected_mission_id.clone(),
                                expedition_state.priority.clone(),
                            )),
                            _ => {
                                let Some(floor) =
                                    data.floors.floors.iter().find(|entry| entry.id == floor_id)
                                else {
                                    return self.last_error = Some(fill_template(
                                        &data.ui_text.game_flow.unknown_floor_template,
                                        &[("{floor}", floor_id.clone())],
                                    ));
                                };

                                let Some(mission_id) = floor.mission_ids.first().cloned() else {
                                    return self.last_error = Some(fill_template(
                                        &data.ui_text.game_flow.floor_no_missions_template,
                                        &[("{floor}", floor.name.clone())],
                                    ));
                                };

                                Ok((mission_id, ExpeditionPriority::Balanced))
                            }
                        }
                    } else {
                        Err(self
                            .data
                            .as_ref()
                            .map(|data| data.ui_text.game_flow.data_unavailable_message.clone())
                            .unwrap_or_default())
                    };

                let Ok((mission_id, priority)) = selection else {
                    self.last_error = selection.err();
                    return;
                };

                self.with_game_state(|game_state, data| {
                    assign_monster_to_expedition(data, game_state, &monster_id, &floor_id)?;
                    configure_expedition_plan(game_state, &floor_id, &mission_id, priority);
                    Ok(())
                });
            }
            UiAction::AssignMonsterToRest(monster_id) => {
                self.with_game_state(|game_state, _| {
                    assign_monster_to_rest(game_state, &monster_id)
                });
            }
            UiAction::AssignMonsterToIdle(monster_id) => {
                self.with_game_state(|game_state, _| {
                    assign_monster_to_idle(game_state, &monster_id)
                });
            }
            UiAction::ReleaseMonster(monster_id) => {
                if self.pending_confirmation
                    != Some(PendingConfirmation::ReleaseMonster(monster_id.clone()))
                {
                    let monster_name = self
                        .game_state
                        .as_ref()
                        .and_then(|state| {
                            state
                                .monsters
                                .iter()
                                .find(|monster| monster.id == monster_id)
                        })
                        .map(|monster| monster.name.as_str())
                        .unwrap_or_else(|| {
                            self.data
                                .as_ref()
                                .map(|data| data.ui_text.game_flow.unknown_companion_label.as_str())
                                .unwrap_or_default()
                        });
                    self.last_error = self.data.as_ref().map(|data| {
                        fill_template(
                            &data.ui_text.game_flow.release_monster_confirmation_template,
                            &[("{monster}", monster_name.to_owned())],
                        )
                    });
                    self.pending_confirmation =
                        Some(PendingConfirmation::ReleaseMonster(monster_id));
                    return;
                }
                self.pending_confirmation = None;
                self.with_game_state(|game_state, _| {
                    release_monster(game_state, &monster_id).map(|_| ())
                });
                if self.last_error.is_none() {
                    // Stay on the page the released companion was on. The window
                    // clamps a page the shrunken roster no longer reaches, so
                    // releasing the last companion on the last page lands on the
                    // new last page rather than an empty panel.
                    let roster_page = match &self.phase {
                        GamePhase::TownOverview(state) => state.roster_page,
                        _ => 0,
                    };
                    self.phase = GamePhase::TownOverview(TownOverviewState::with_roster_page(
                        &self
                            .data
                            .as_ref()
                            .map(|data| data.ui_text.game_flow.roster_updated_message.clone())
                            .unwrap_or_default(),
                        roster_page,
                    ));
                }
            }
            UiAction::PurchaseBuilding(building_id) => {
                self.with_game_state(|game_state, data| {
                    purchase_building(data, game_state, &building_id).map(|_| ())
                });
            }
            UiAction::PayDebtNow => {
                self.with_game_state(|game_state, data| pay_debt_now(data, game_state));
                if self.last_error.is_none() {
                    let status = self
                        .data
                        .as_ref()
                        .map(|data| data.ui_text.game_flow.debt_payment_sent_message.clone())
                        .unwrap_or_default();
                    self.apply_phase_status(&status);
                }
            }
            UiAction::HatchSelectedEgg(egg_id, species_id_override) => {
                self.hatch_selected_egg_with_reveal(&egg_id, species_id_override.as_deref());
            }
            UiAction::ReplaceMonsterWithEgg(egg_id, species_id_override, monster_id) => {
                self.replace_monster_with_egg_with_reveal(
                    &egg_id,
                    species_id_override.as_deref(),
                    &monster_id,
                );
            }
            UiAction::ConvertEgg(egg_id, conversion) => {
                self.with_game_state(|game_state, data| {
                    convert_egg(data, game_state, &egg_id, conversion).map(|_| ())
                });
            }
            UiAction::ContinueAfterHatch => self.continue_after_hatch(),
            UiAction::ResolveDay => self.resolve_active_day(),
            UiAction::ContinueAfterResults => {
                self.phase = GamePhase::TownOverview(TownOverviewState::new(
                    &self
                        .data
                        .as_ref()
                        .map(|data| data.ui_text.game_flow.new_day_message.clone())
                        .unwrap_or_default(),
                ));
            }
            UiAction::ContinueTheHall => {
                let status = self
                    .data
                    .as_ref()
                    .map(|data| data.ui_text.game_flow.road_open_message.clone())
                    .unwrap_or_default();
                self.phase = GamePhase::TownOverview(TownOverviewState::new(&status));
            }
            UiAction::OpenCredits => self.phase = GamePhase::Credits,
            UiAction::ReturnToEnding => self.phase = GamePhase::CampaignEnding,
        }
    }
}
