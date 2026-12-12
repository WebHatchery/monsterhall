//! Seeding the game into a named screen for the headless capture harness.
//!
//! Split out of `actions.rs` when that file crossed the 800-line limit. This is
//! tooling rather than gameplay: nothing here runs in a real campaign, and it
//! exists so a screenshot can show a panel in the state where its bugs are
//! visible rather than the state where they are not.

use super::*;

impl Game {
    /// Drives the game to a named screen for the screenshot harness.
    ///
    /// The capture hook boots to the main menu and photographs whatever is
    /// there, so every screen built since has gone unphotographed. This starts a
    /// campaign, plays the opening out, and navigates — the same actions a
    /// player would take, so a scene that cannot be reached this way is a scene
    /// the player cannot reach either.
    pub fn seed_capture_scene(&mut self, scene: &str) {
        macroquad_toolkit::menu::close();
        self.is_settings_open = false;
        if scene == "loading" {
            self.phase = GamePhase::Loading(LoadingState::new("Bootstrapping data catalogs"));
            return;
        }
        // The boot flow already lands on the main menu; starting a campaign
        // first would photograph the town under the menu's name.
        if matches!(scene, "mainmenu" | "menu" | "settings") {
            self.phase = GamePhase::MainMenu(self.main_menu_state());
            if scene == "settings" {
                self.apply_action(UiAction::OpenSharedSettings);
            }
            return;
        }
        self.apply_action(UiAction::StartNewGame);
        // A fresh save prompts for confirmation; the second press is the answer.
        if self.last_error.is_some() {
            self.apply_action(UiAction::StartNewGame);
        }
        // The opening is not one button: BuildRoom and FirstClient each need
        // their own action, and the hatch detours through a reveal. Sending
        // ContinueOpening at every step leaves the campaign stuck on "Make The
        // Hall Useful", which is where the first round of captures were taken.
        for _ in 0..24 {
            if let GamePhase::OpeningChapter(state) = &self.phase {
                let step = match state.step {
                    OpeningChapterStep::Camp => "opening_camp",
                    OpeningChapterStep::Discovery => "opening_discovery",
                    OpeningChapterStep::Incubation => "opening_incubation",
                    OpeningChapterStep::Hatch => "opening_hatch",
                    OpeningChapterStep::BuildRoom => "opening_build_room",
                    OpeningChapterStep::FirstClient => "opening_first_client",
                    OpeningChapterStep::Complete => break,
                };
                if scene == step {
                    return;
                }
            }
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
        }

        if scene == "pause" {
            macroquad_toolkit::menu::open();
            return;
        }
        if scene == "window_size" {
            // The legacy sheet is still rendered but has no current menu action.
            self.is_settings_open = true;
            return;
        }

        // A `_full` suffix fills the guild to its population cap first. The
        // roster panels only misbehave once the guild is crowded, and a fresh
        // campaign has one companion — so without this the harness can only ever
        // photograph the state where the bug is invisible.
        let scene = match scene.strip_suffix("_full") {
            Some(base) => {
                self.fill_roster_for_capture();
                base
            }
            None => scene,
        };

        if matches!(
            scene,
            "campaign_ending"
                | "campaign_credits"
                | "campaign_complete_journal"
                | "campaign_complete_menu"
        ) {
            self.prepare_completed_campaign_capture();
            match scene {
                "campaign_credits" => self.apply_action(UiAction::OpenCredits),
                "campaign_complete_journal" => {
                    self.apply_action(UiAction::ContinueTheHall);
                    self.apply_action(UiAction::OpenJournal);
                }
                "campaign_complete_menu" => self.apply_action(UiAction::ReturnToMainMenu),
                _ => {}
            }
            return;
        }

        // Cross-screen fit review without editing campaign saves or authored data.
        let scene = if let Some(base) = scene.strip_prefix("stress_") {
            macroquad_toolkit::ui::set_min_ui_font_size(22.0);
            if let Some(game) = self.game_state.as_mut() {
                game.resources.gold = 0;
                if let Some(debt) = game.debt.as_mut() {
                    debt.days_until_due = 0;
                    debt.status_message = "Payment overdue".into();
                }
                if let Some(m) = game.monsters.first_mut() {
                    m.name = "Anastasia von Silberlicht".into();
                    m.injury = 85;
                }
            }
            if let Some(data) = self.data.as_mut() {
                data.ui_text.common.expedition_desk_button = "Expedition vorbereiten".into();
            }
            base
        } else {
            scene
        };
        if scene == "town_empty" {
            if let Some(game) = self.game_state.as_mut() {
                game.monsters.clear();
            }
            self.apply_action(UiAction::ReturnToTownOverview);
            return;
        }
        if matches!(scene, "hatchery_ready" | "hatch_reveal") {
            self.fill_roster_for_capture();
            if let Some(game) = self.game_state.as_mut() {
                game.monsters.truncate(1);
            }
            self.apply_action(UiAction::OpenHatcheryManagement);
            if scene == "hatch_reveal" {
                self.apply_action(UiAction::HatchSelectedEgg(
                    "egg_001".into(),
                    Some("slime_companion".into()),
                ));
                if let GamePhase::HatchReveal(state) = &mut self.phase {
                    state.started_at_seconds -= 3.;
                }
            }
            return;
        }
        if scene == "planner_locked" {
            self.apply_action(UiAction::OpenTownManagement);
            if let Some(id) = self.data.as_ref().and_then(|d| {
                d.buildings
                    .buildings
                    .iter()
                    .find(|b| !b.prerequisite_building_ids.is_empty())
                    .map(|b| b.id.clone())
            }) {
                self.apply_action(UiAction::SelectTownBuilding(id));
            }
            return;
        }
        if scene == "projects_capped" {
            if let (Some(game), Some(data)) = (self.game_state.as_mut(), self.data.as_ref()) {
                for b in &data.buildings.buildings {
                    game.town
                        .constructed_building_ids
                        .extend(std::iter::repeat_n(
                            b.id.clone(),
                            usize::from(b.build_limit),
                        ));
                }
            }
            self.apply_action(UiAction::OpenTownManagement);
            self.apply_action(UiAction::SelectTownBuildingGroup("projects".into()));
            return;
        }
        let action = match scene {
            "town" | "townoverview" | "town_ledger" => Some(UiAction::ReturnToTownOverview),
            "townmanagement" | "planner" | "planner_inspect" | "projects" => {
                Some(UiAction::OpenTownManagement)
            }
            "guildhall" | "guildjobs" => Some(UiAction::OpenGuildHallManagement),
            "contracts" | "contractdesk" | "contracts_paged" => Some(UiAction::OpenContractDesk),
            "hatchery" | "hatchery_replacement" => Some(UiAction::OpenHatcheryManagement),
            "expedition" => Some(UiAction::OpenExpeditionPlanning),
            "journal" | "journal_paged" => Some(UiAction::OpenJournal),
            "profile" => self
                .game_state
                .as_ref()
                .and_then(|state| state.monsters.first())
                .map(|monster| UiAction::OpenMonsterProfile(monster.id.clone())),
            "dayresults" => Some(UiAction::ResolveDay),
            _ => None,
        };
        if let Some(action) = action {
            self.apply_action(action);
        }
        if scene == "town_ledger" {
            self.apply_action(UiAction::ToggleTownHelp);
        } else if scene == "planner_inspect" {
            self.apply_action(UiAction::ToggleInspection);
        } else if scene == "projects" {
            self.apply_action(UiAction::SelectTownBuildingGroup("projects".into()));
        } else if scene == "expedition" {
            if let (Some(game), GamePhase::ExpeditionPlanning(plan)) =
                (&self.game_state, &self.phase)
            {
                if game.monsters.len() > 1 {
                    let floor = plan.selected_floor_id.clone();
                    let ids = game
                        .monsters
                        .iter()
                        .filter(|m| !crate::engine::is_booked_for_contract(game, &m.id))
                        .take(usize::from(game.town.party_size))
                        .map(|m| m.id.clone())
                        .collect::<Vec<_>>();
                    for id in ids {
                        self.apply_action(UiAction::AssignMonsterToExpedition(id, floor.clone()));
                    }
                }
            }
        } else if let Some(panel) = scene.strip_prefix("expedition_") {
            use crate::state::ExpeditionView;

            self.prepare_deep_expedition_capture();
            let view = match panel {
                "roster" => ExpeditionView::Roster,
                "mission" => ExpeditionView::Mission,
                "approach" => ExpeditionView::Approach,
                "details" => ExpeditionView::Details,
                "companion" => {
                    let Some(monster) = self.game_state.as_ref().and_then(|g| g.monsters.first())
                    else {
                        return;
                    };
                    ExpeditionView::Companion(monster.id.clone())
                }
                _ => return,
            };
            self.apply_action(UiAction::ExpeditionView(view));
        } else if scene == "contracts_deep" {
            self.prepare_deep_contract_capture();
        } else if scene == "dayresults_deep" {
            self.prepare_deep_results_capture();
        } else if scene == "contracts_paged" {
            self.apply_action(UiAction::FilterCandidates(crate::state::MatchFilter::All));
            if let GamePhase::ContractDesk(s) = &mut self.phase {
                s.team.set_offset(1200.);
            }
        } else if scene == "journal_paged" {
            self.apply_action(UiAction::ShowRelicArchivePage(1));
        } else if scene == "hatchery_replacement" {
            self.prepare_replacement_capture();
        }
    }

    /// Seeds all four authored finish conditions, then enters the ending through
    /// the same one-shot engine transition used by a resolved player action.
    fn prepare_completed_campaign_capture(&mut self) {
        let Some(game_state) = self.game_state.as_mut() else {
            return;
        };
        game_state.current_day = 217;
        game_state.debt = None;
        game_state
            .town
            .floor_surveys
            .push(crate::state::FloorSurveyState {
                floor_id: "crown_of_the_worldroot".to_owned(),
                surveys: 1,
            });
        game_state.story_progress.completed_contract_template_ids = vec![
            "crown_opening_audience".to_owned(),
            "fourfold_anchor_protocol".to_owned(),
        ];
        game_state.story_progress.paid_debt_milestone_ids = vec!["founders_due_7".to_owned()];
        if crate::engine::try_complete_campaign(game_state, 217) {
            self.phase = GamePhase::CampaignEnding;
        }
    }

    /// Opens the full-roster replacement chooser through its visible actions.
    fn prepare_replacement_capture(&mut self) {
        let selection = self.game_state.as_ref().and_then(|state| {
            Some((
                state.egg_inventory.first()?.id.clone(),
                state
                    .egg_inventory
                    .first()?
                    .possible_species_ids
                    .first()?
                    .clone(),
                state.monsters.first()?.id.clone(),
            ))
        });
        let Some((egg_id, species_id, monster_id)) = selection else {
            return;
        };
        self.apply_action(UiAction::SelectHatchReplacementSpecies(species_id.clone()));
        self.apply_action(UiAction::SelectHatchReplacement(
            egg_id, species_id, monster_id,
        ));
    }

    /// Resolves one Worldroot Gate run with its floor-specific event as the
    /// only eligible prose. This keeps the capture deterministic while still
    /// exercising the real assignment, resolution, and event-selection paths.
    fn prepare_deep_results_capture(&mut self) {
        let Some(data) = self.data.as_mut() else {
            return;
        };
        let floor_id = "worldroot_gate".to_owned();
        let floor_ids = data
            .floors
            .floors
            .iter()
            .map(|floor| floor.id.clone())
            .collect::<Vec<_>>();
        data.events
            .events
            .retain(|event| event.id == "tower_worldroot_gate_knock");

        let Some(game_state) = self.game_state.as_mut() else {
            return;
        };
        game_state.town.unlocked_floor_ids = floor_ids;
        let Some(monster_id) = game_state.monsters.last().map(|monster| monster.id.clone()) else {
            return;
        };
        if let Some(monster) = game_state
            .monsters
            .iter_mut()
            .find(|monster| monster.id == monster_id)
        {
            monster.current_job = crate::state::CompanionJobState::Idle;
        }

        self.apply_action(UiAction::OpenExpeditionPlanning);
        self.apply_action(UiAction::SelectExpeditionFloor(floor_id.clone()));
        self.apply_action(UiAction::AssignMonsterToExpedition(monster_id, floor_id));
        self.apply_action(UiAction::ResolveDay);
    }

    /// Puts the final request chain's own patron at the desk so atlas slots
    /// beyond the original three are exercised by the screenshot harness.
    fn prepare_deep_contract_capture(&mut self) {
        let request = self.data.as_ref().and_then(|data| {
            let game_state = self.game_state.as_ref()?;
            let template = data
                .contracts
                .requests
                .iter()
                .find(|template| template.id == "deep_concordat")?;
            Some(crate::engine::request_from_template(
                data, game_state, template, 2,
            ))
        });
        let Some(request) = request else {
            return;
        };
        let request_id = request.request_id.clone();
        if let Some(game_state) = self.game_state.as_mut() {
            if !game_state
                .town
                .unlocked_room_ids
                .contains(&request.requested_room_id)
            {
                game_state
                    .town
                    .unlocked_room_ids
                    .push(request.requested_room_id.clone());
            }
            game_state.active_contracts = vec![request];
        }
        self.apply_action(UiAction::OpenContractDesk);
        self.apply_action(UiAction::SelectContractRequest(request_id));
    }

    /// Opens the final authored floor with the campaign state needed to make
    /// its route, supplies, art, and countermeasure readouts visible together.
    fn prepare_deep_expedition_capture(&mut self) {
        let floor_ids = self
            .data
            .as_ref()
            .map(|data| {
                data.floors
                    .floors
                    .iter()
                    .map(|floor| floor.id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        // The penultimate floor shows both deep-floor context systems: its own
        // hazard counters and the route still leading to the final gate.
        let Some(deep_floor_id) = floor_ids.get(floor_ids.len().saturating_sub(2)).cloned() else {
            return;
        };
        let Some(game_state) = self.game_state.as_mut() else {
            return;
        };
        game_state.town.unlocked_floor_ids =
            floor_ids[..floor_ids.len().saturating_sub(1)].to_vec();
        let counter_monster_id = game_state
            .monsters
            .iter()
            .find(|monster| monster.species_id == "threadseer_weaver")
            .map(|monster| monster.id.clone());
        self.apply_action(UiAction::OpenExpeditionPlanning);
        self.apply_action(UiAction::SelectExpeditionFloor(deep_floor_id.clone()));
        if let Some(monster_id) = counter_monster_id {
            self.apply_action(UiAction::AssignMonsterToExpedition(
                monster_id,
                deep_floor_id,
            ));
        }
    }

    /// Pads the roster to the population cap, and the hatchery to more eggs than
    /// its column can show, so a screenshot shows a crowded guild.
    ///
    /// Capture-only: it copies what is already there rather than playing out a
    /// year, because what is being photographed is the panel, not the campaign
    /// that produced it. Every list this fills is one that only misbehaves once
    /// it is full.
    fn fill_roster_for_capture(&mut self) {
        let Some(data) = self.data.as_ref() else {
            return;
        };
        let Some(game_state) = self.game_state.as_mut() else {
            return;
        };
        let Some(template) = game_state.monsters.first().cloned() else {
            return;
        };
        let cap = usize::from(data.config.new_game.max_population_cap);
        let max_rank = crate::engine::max_quality_rank(&data.config.day_cycle);
        for index in game_state.monsters.len()..cap {
            let mut copy = template.clone();
            copy.id = format!("monster_{:03}", index + 1);
            copy.name = format!("{} {}", template.name, index + 1);
            copy.current_job = crate::state::CompanionJobState::Idle;
            // Twenty copies of one companion photograph every screen that
            // discriminates between them as though it held a single opinion:
            // the contract desk drew twenty identical "Eligible" cards, so its
            // refusals, its half-pay candidates and its star ladder could not
            // appear in a capture at all. Spread rank, training and standing.
            copy.quality_rank = (index as u8 % max_rank) + 1;
            let step = index as u32 % 4;
            copy.bond = step * 4;
            copy.reputation = step as i32 * 3;
            copy.skills.scouting = template.skills.scouting * step;
            copy.skills.guarding = template.skills.guarding * step;
            copy.skills.hospitality = template.skills.hospitality * step;
            copy.skills.charm = template.skills.charm * step;
            copy.work_history.scouting_runs = template.work_history.scouting_runs * step;
            copy.work_history.hospitality_jobs = template.work_history.hospitality_jobs * step;
            copy.work_history.contracts_completed = step;
            // And one species twenty times over is the same blindness one level
            // down: wage, role, stats, portrait and every floor's
            // `required_roster` all key off species, and a capture of twenty
            // slimes cannot show any of it. The stats and traits come with the
            // species, because a companion carries the block she hatched with —
            // a slime wearing a gargoyle's name would photograph a creature the
            // game cannot produce.
            if let Some(species) = data.species.species.get(index % data.species.species.len()) {
                copy.species_id = species.id.clone();
                copy.stats = species.base_stats.clone();
                copy.trait_ids = species.starting_traits.clone();
                if let Some(pool) =
                    data.monster_names.name_pools.iter().find(|pool| {
                        pool.species_ids.contains(&species.id) && !pool.names.is_empty()
                    })
                {
                    let preferred = (index / data.species.species.len()) % pool.names.len();
                    if let Some(name) = pool
                        .names
                        .iter()
                        .cycle()
                        .skip(preferred)
                        .take(pool.names.len())
                        .find(|name| {
                            !game_state
                                .monsters
                                .iter()
                                .any(|monster| monster.name == name.as_str())
                        })
                    {
                        copy.name = name.clone();
                    }
                }
            }
            // And a guild that has been worked. Every copy carried zero
            // fatigue, stress, injury and instability, so the condition badges,
            // the worn notes on the guild-job and expedition cards and anything
            // instability-gated had never been photographed holding a number —
            // the three meters only mean something once they are not zero.
            // Spread across the roster rather than raised uniformly, because
            // what these screens are for is telling one companion from another.
            let wear = index as u32 % 5;
            copy.fatigue = wear * 22;
            copy.stress = wear * 14;
            copy.injury = (wear % 3) * 9;
            copy.corruption = (index as u32 % 7) * 34;
            game_state.monsters.push(copy);
        }

        let egg_template = game_state.egg_inventory.first().cloned();
        for index in game_state.egg_inventory.len()..12 {
            let egg = match &egg_template {
                Some(template) => crate::state::EggState {
                    id: format!("egg_{:03}", index + 1),
                    grade_score: (index as u32 * 3) % 20,
                    ..template.clone()
                },
                None => crate::state::EggState {
                    id: format!("egg_{:03}", index + 1),
                    source_floor_id: "tower_core".to_owned(),
                    possible_species_ids: vec!["slime_companion".to_owned()],
                    selected_species_id: None,
                    incubation_state: crate::state::EggIncubationState::Raw,
                    grade_score: (index as u32 * 3) % 20,
                    preparation_focus: None,
                },
            };
            game_state.egg_inventory.push(egg);
        }
        game_state.resources.eggs = game_state.egg_inventory.len() as u32;

        // A late-campaign purse. Every capture so far has photographed a day-one
        // economy — three-digit gold against a game that reaches seven — so a
        // number too wide for its tile would never have shown up in one. These
        // are the ten-seed day-365 maxima from the balance reports.
        game_state.resources.gold = 2_050_396;
        game_state.resources.arcane_residue = 120_248;
        game_state.resources.relics = 292;
        game_state.resources.tower_materials = 48_610;
        let archive_start = data.relics.relics.len().saturating_sub(12);
        game_state.town.discovered_relic_ids = data.relics.relics[archive_start..]
            .iter()
            .map(|relic| relic.id.clone())
            .collect();

        // And the campaign log, which is the list in this game that grows
        // largest and was the last one no capture had ever seen full. It gains
        // about twelve entries a day and is never trimmed, so a day-365 save
        // carries roughly 4,600. A journal photographed at nine entries is a
        // journal photographed in the one state where nothing about it can be
        // wrong.
        // Filled to the bound the campaign log is now held to, which is what a
        // long campaign actually carries — padding past it photographs a state
        // the game trims away on the next resolved day.
        let logged_entries = data.config.persistence.max_event_log_entries.max(1);
        for entry in game_state.event_log.len()..logged_entries {
            game_state.event_log.push(format!(
                "Day {} of the guild's business was recorded.",
                entry / 12
            ));
        }

        // And put the guild to work. The day-results panels are filled by
        // companions who *did* something, so a crowded roster of idlers
        // photographs them just as empty as a roster of one. The job limit is
        // raised to match, because on day one it is small enough that the guild
        // cannot fill its own report however many companions it has.
        game_state.town.town_job_limit = game_state.monsters.len() as u8;
        if let Some(room_id) = game_state.town.unlocked_room_ids.first().cloned() {
            let monster_ids = game_state
                .monsters
                .iter()
                .map(|monster| monster.id.clone())
                .collect::<Vec<_>>();
            for monster_id in monster_ids {
                let _ = crate::engine::assign_monster_to_room(game_state, &monster_id, &room_id);
            }
        }

        // Book the first companion onto the first live offer, so the crowded
        // captures show the "On Contract" state the assignment panels grew. A
        // companion who cannot be rostered is only visible once somebody is.
        let booking = game_state
            .active_contracts
            .iter()
            .position(|request| request.status.is_live());
        if let (Some(index), Some(monster_id)) = (
            booking,
            game_state
                .monsters
                .first()
                .map(|monster| monster.id.clone()),
        ) {
            let request = &mut game_state.active_contracts[index];
            request.assigned_monster_id = Some(monster_id);
            request.status = crate::state::ContractStatus::Accepted;
        }

        // And a second booking taken by somebody the contract would refuse,
        // which the engine still accepts and pays half for. That path has
        // existed for the game's whole life and no capture has ever contained
        // it, so the day's report has never been read with a partial completion
        // in it.
        let half_pay_candidate = game_state
            .monsters
            .iter()
            .find(|monster| monster.skills.scouting == 0 && monster.skills.hospitality == 0)
            .map(|monster| monster.id.clone());
        let second_offer = game_state
            .active_contracts
            .iter()
            .position(|request| matches!(request.status, crate::state::ContractStatus::Pending));
        if let (Some(index), Some(monster_id)) = (second_offer, half_pay_candidate) {
            let request = &mut game_state.active_contracts[index];
            request.assigned_monster_id = Some(monster_id);
            request.status = crate::state::ContractStatus::Accepted;
        }
    }
}
