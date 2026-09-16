use super::*;

/// A `Game` wired to test data with autosave off, so driving it touches no
/// files. Everything else is the real thing: the same `apply_action`
/// dispatch and the same phase machine a player goes through.
fn headless_game() -> Game {
    let mut data = crate::support::test_game_data();
    data.config.persistence.autosave_enabled = false;
    let mut game = Game::from_data(data);
    *game.phase_mut() = GamePhase::MainMenu(MainMenuState::with_campaign_status(false, false));
    game
}

/// Plays the scripted opening through the same actions the opening screen
/// sends, and leaves the campaign where a player would be on day one.
///
/// This became drivable only once `apply_action` stopped calling
/// `get_time()` inline: that panics without a macroquad window, so the
/// opening — the sequence every new player hits first — could not be
/// exercised through the action layer at all.
fn game_through_the_opening() -> Game {
    let mut game = headless_game();
    *game.game_state_mut() = Some(monsterhall::engine::create_new_game_state(
        game.data().expect("test data should load"),
    ));
    *game.phase_mut() =
        GamePhase::OpeningChapter(OpeningChapterState::new(OpeningChapterStep::Camp));

    for _ in 0..24 {
        match game.phase() {
            GamePhase::OpeningChapter(state) => match state.step {
                OpeningChapterStep::BuildRoom => game.dispatch_action(UiAction::BuildOpeningRoom),
                OpeningChapterStep::FirstClient => {
                    game.dispatch_action(UiAction::ResolveOpeningClient)
                }
                OpeningChapterStep::Complete => break,
                _ => game.dispatch_action(UiAction::ContinueOpening),
            },
            GamePhase::HatchReveal(_) => game.dispatch_action(UiAction::ContinueAfterHatch),
            _ => break,
        }
        assert!(
            game.last_error().is_none(),
            "the opening should never refuse a step a player can only take in order: {:?}",
            game.last_error()
        );
    }
    game
}

#[test]
fn journal_archive_page_action_preserves_log_position() {
    let mut game = game_through_the_opening();
    game.dispatch_action(UiAction::OpenJournal);
    if let GamePhase::Journal(state) = game.phase_mut() {
        state.event_log_scroll = 7;
    }

    game.dispatch_action(UiAction::ShowRelicArchivePage(2));

    let GamePhase::Journal(state) = game.phase() else {
        panic!("archive paging should remain in the Journal");
    };
    assert_eq!(state.relic_archive_page, 2);
    assert_eq!(state.event_log_scroll, 7);
}

/// The opening is a linear phase with no way to earn, so a step the player
/// cannot afford is a permanent soft-lock on every new campaign. Driving it
/// through the real actions checks the dispatch and the phase transitions
/// too, not just the engine arithmetic two journal tests already cover.
#[test]
fn the_opening_plays_out_through_the_actions_a_player_sends() {
    let game = game_through_the_opening();
    let state = game
        .game_state()
        .expect("the opening should leave a campaign");

    assert_eq!(
        state.story_progress.opening_step,
        OpeningChapterStep::Complete,
        "the opening did not finish"
    );
    assert!(state.story_progress.first_companion_hatched);
    assert!(state.story_progress.first_room_built);
    assert!(state.story_progress.first_client_completed);
    assert_eq!(state.monsters.len(), 1, "the guild should have its founder");
    assert!(
        state
            .town
            .unlocked_room_ids
            .iter()
            .any(|id| id == "common_room"),
        "the first room should be open for business"
    );
}

/// Starts a campaign at the point the scripted opening ends.
fn game_past_the_opening() -> Game {
    let mut game = game_through_the_opening();
    let mut game_state = game
        .game_state_mut()
        .take()
        .expect("opening leaves a campaign");
    let data = game.data().expect("test data should load");
    monsterhall::engine::initialize_first_debt(data, &mut game_state)
        .expect("first debt should initialize");
    *game.game_state_mut() = Some(game_state);
    *game.phase_mut() = GamePhase::TownOverview(TownOverviewState::new("ready"));
    game
}

/// Plays sixty days through the actions a player actually sends.
///
/// Every other test in this repo calls engine functions directly, and so
/// does the balance harness — nothing exercised `apply_action`, the phase
/// machine, or the transitions between them. That is the same blind spot
/// that hid the save-path bugs: a surface the simulation never runs. This
/// staffs the hall, books the desk and sends a party down each day before
/// ending it, so the assignment rules and their refusals are on the path
/// too.
#[test]
fn a_campaign_plays_through_the_action_layer_without_getting_stuck() {
    let mut game = game_past_the_opening();
    let mut days_played = 0;

    for _ in 0..200 {
        match game.phase() {
            GamePhase::DayResults(_) => game.dispatch_action(UiAction::ContinueAfterResults),
            _ => {
                let (monster_ids, offered, floor_id) = {
                    let state = game.game_state().expect("campaign should be active");
                    (
                        state
                            .monsters
                            .iter()
                            .map(|m| m.id.clone())
                            .collect::<Vec<_>>(),
                        state
                            .active_contracts
                            .iter()
                            .filter(|contract| {
                                matches!(
                                    contract.status,
                                    monsterhall::state::ContractStatus::Pending
                                )
                            })
                            .map(|contract| contract.request_id.clone())
                            .collect::<Vec<_>>(),
                        state.town.unlocked_floor_ids.first().cloned(),
                    )
                };

                // Spread the roster across all three kinds of work. Some of
                // these are legitimately refused — a booked companion cannot
                // take a room shift — so the errors are cleared rather than
                // asserted on; what matters is that nothing wedges.
                for (index, monster_id) in monster_ids.iter().enumerate() {
                    match index % 3 {
                        0 => game.dispatch_action(UiAction::AssignMonsterToRoom(
                            monster_id.clone(),
                            "common_room".to_owned(),
                        )),
                        1 => {
                            if let Some(request_id) = offered.first() {
                                game.dispatch_action(UiAction::AssignMonsterToGuest(
                                    request_id.clone(),
                                    monster_id.clone(),
                                ));
                            }
                        }
                        _ => {
                            if let Some(floor_id) = &floor_id {
                                game.dispatch_action(UiAction::AssignMonsterToExpedition(
                                    monster_id.clone(),
                                    floor_id.clone(),
                                ));
                            }
                        }
                    }
                    // A refused optional assignment should not block the next
                    // visible action in this flow.
                }

                let before = game.game_state().map(|state| state.current_day);
                game.dispatch_action(UiAction::ResolveDay);
                let after = game.game_state().map(|state| state.current_day);
                assert_ne!(
                    before,
                    after,
                    "ending the day did not advance it: {:?}",
                    game.last_error()
                );
                days_played += 1;
                if days_played == 60 {
                    break;
                }
            }
        }
    }

    assert_eq!(days_played, 60, "the campaign stalled before sixty days");
    let data = game.data().expect("test data");
    let state = game.game_state().expect("campaign should still exist");
    monsterhall::engine::validate_game_state_references(data, state)
        .expect("sixty days of play should leave a valid campaign");
}

#[test]
fn hatchery_target_selection_reaches_the_existing_replacement_action() {
    let mut game = game_through_the_opening();
    let cap = monsterhall::engine::effective_population_cap(
        game.data().expect("test data should load"),
        game.game_state().expect("opening should leave a campaign"),
    );
    let (cap, egg_id, target_id) = {
        let state = game
            .game_state_mut()
            .as_mut()
            .expect("opening should leave a campaign");
        state.resources.gold = 100_000;
        state.resources.tower_materials = 100_000;
        state.resources.arcane_residue = 100_000;
        state.resources.relics = 100_000;
        while state.monsters.len() < cap {
            let mut monster = state.monsters[0].clone();
            let next_number = state.monsters.len() + 1;
            monster.id = format!("monster_{next_number:03}");
            monster.name = format!("Action Test {next_number}");
            state.monsters.push(monster);
        }
        monsterhall::engine::create_opening_egg(state, "slime_companion");
        (
            cap,
            state.egg_inventory[0].id.clone(),
            state.monsters[0].id.clone(),
        )
    };
    *game.phase_mut() = GamePhase::HatcheryManagement(HatcheryManagementState::with_scroll(
        Some(egg_id.clone()),
        "ready",
        0,
    ));

    game.dispatch_action(UiAction::SelectHatchReplacementSpecies(
        "slime_companion".to_owned(),
    ));
    match game.phase() {
        GamePhase::HatcheryManagement(state) => assert_eq!(
            state.selected_replacement_species_id.as_deref(),
            Some("slime_companion")
        ),
        phase => panic!("species selection left the hatchery phase: {phase:?}"),
    }

    game.dispatch_action(UiAction::SelectHatchReplacement(
        egg_id.clone(),
        "slime_companion".to_owned(),
        target_id.clone(),
    ));
    match game.phase() {
        GamePhase::HatcheryManagement(state) => assert_eq!(
            state.selected_replacement_monster_id.as_deref(),
            Some(target_id.as_str())
        ),
        phase => panic!("target selection left the hatchery phase: {phase:?}"),
    }

    game.dispatch_action(UiAction::ReplaceMonsterWithEgg(
        egg_id,
        Some("slime_companion".to_owned()),
        target_id,
    ));

    assert!(
        game.last_error().is_none(),
        "replacement failed: {:?}",
        game.last_error()
    );
    assert!(matches!(game.phase(), GamePhase::HatchReveal(_)));
    assert_eq!(
        game.game_state()
            .expect("replacement should keep the campaign")
            .monsters
            .len(),
        cap
    );
}

#[test]
fn releasing_a_companion_requires_the_same_visible_action_twice() {
    let mut game = game_past_the_opening();
    let monster_id = {
        let state = game
            .game_state_mut()
            .as_mut()
            .expect("campaign should exist");
        let mut second = state.monsters[0].clone();
        second.id = "monster_confirmation_test".to_owned();
        second.name = "Confirmation Test".to_owned();
        let id = second.id.clone();
        state.monsters.push(second);
        id
    };

    game.dispatch_action(UiAction::ReleaseMonster(monster_id.clone()));
    assert!(game
        .game_state()
        .expect("campaign should remain")
        .monsters
        .iter()
        .any(|monster| monster.id == monster_id));
    assert!(game
        .last_error()
        .is_some_and(|message| { message.contains("Click Release again to confirm") }));

    game.dispatch_action(UiAction::ReleaseMonster(monster_id.clone()));
    assert!(!game
        .game_state()
        .expect("campaign should remain")
        .monsters
        .iter()
        .any(|monster| monster.id == monster_id));
}

#[test]
fn declining_an_offer_requires_the_same_visible_action_twice() {
    let mut game = game_past_the_opening();
    let request_id = game
        .game_state()
        .expect("campaign should exist")
        .active_contracts
        .first()
        .expect("opening should seed requests")
        .request_id
        .clone();

    game.dispatch_action(UiAction::DeclineContract(request_id.clone()));
    let status_after_first = game
        .game_state()
        .expect("campaign should remain")
        .active_contracts
        .iter()
        .find(|request| request.request_id == request_id)
        .expect("offer should remain after first click")
        .status
        .clone();
    assert!(matches!(
        status_after_first,
        monsterhall::state::ContractStatus::Pending
    ));
    assert!(game
        .last_error()
        .is_some_and(|message| { message.contains("Click Decline Offer again to confirm") }));

    game.dispatch_action(UiAction::DeclineContract(request_id.clone()));
    assert!(!game
        .game_state()
        .expect("campaign should remain")
        .active_contracts
        .iter()
        .any(|request| request.request_id == request_id));
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn manual_save_and_autosave_share_the_durable_atomic_path() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_action_save_{}.json",
        std::process::id()
    ));
    let backup = path.with_file_name(format!(
        "{}.bak",
        path.file_name()
            .and_then(|name| name.to_str())
            .expect("temp path should have a file name")
    ));
    let mut game = game_past_the_opening();
    {
        let data = game.data_mut().expect("test data should load");
        data.config.persistence.native_save_path =
            path.to_str().expect("temp path should be utf-8").to_owned();
        data.config.persistence.autosave_enabled = true;
    }

    game.dispatch_action(UiAction::SaveGame);
    assert!(game.last_error().is_none(), "manual save should succeed");
    game.game_state_mut()
        .as_mut()
        .expect("campaign should exist")
        .current_day = 22;
    game.dispatch_action(UiAction::ResolveDay);
    assert!(
        game.last_error().is_none(),
        "day-ending autosave should succeed"
    );

    let (saved, status) = monsterhall::state::load_compatible_save_data(
        path.to_str().expect("temp path should be utf-8"),
        game.data()
            .expect("test data should load")
            .config
            .save_version,
    )
    .expect("autosave should load");
    assert_eq!(saved.game_state.current_day, 23);
    assert!(!status.migrated_schema);
    assert!(!status.imported_legacy_file);
    assert!(!status.recovered_backup);
    assert!(
        backup.exists(),
        "autosave should retain the manual generation"
    );

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(backup);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn final_payment_opens_and_autosaves_the_ending_then_continue_paths_work() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_positive_ending_{}.json",
        std::process::id()
    ));
    let backup = path.with_file_name(format!(
        "{}.bak",
        path.file_name()
            .and_then(|name| name.to_str())
            .expect("temp path should have a file name")
    ));
    let mut game = game_past_the_opening();
    let final_milestone = game
        .data()
        .expect("test data")
        .debt_milestones
        .milestones
        .iter()
        .find(|milestone| milestone.id == "founders_due_7")
        .expect("final debt milestone")
        .clone();
    {
        let data = game.data_mut().expect("test data");
        data.config.persistence.native_save_path =
            path.to_str().expect("temp path should be utf-8").to_owned();
        data.config.persistence.autosave_enabled = true;
        let state = game.game_state_mut().as_mut().expect("campaign");
        state.current_day = 217;
        state
            .town
            .floor_surveys
            .push(monsterhall::state::FloorSurveyState {
                floor_id: "crown_of_the_worldroot".to_owned(),
                surveys: 1,
            });
        state.story_progress.completed_contract_template_ids = vec![
            "crown_opening_audience".to_owned(),
            "fourfold_anchor_protocol".to_owned(),
        ];
        state.resources.gold = final_milestone.amount_due;
        state.debt = Some(monsterhall::state::DebtState {
            active_milestone_id: final_milestone.id,
            current_balance_due: final_milestone.amount_due,
            days_until_due: 1,
            ..monsterhall::state::DebtState::default()
        });
    }

    game.dispatch_action(UiAction::PayDebtNow);
    assert!(matches!(game.phase(), GamePhase::CampaignEnding));
    let (saved, _) = monsterhall::state::load_compatible_save_data(
        path.to_str().expect("temp path should be utf-8"),
        game.data().expect("test data").config.save_version,
    )
    .expect("ending autosave should load");
    assert_eq!(
        saved
            .game_state
            .campaign_completion
            .as_ref()
            .map(|end| end.day),
        Some(217)
    );

    game.dispatch_action(UiAction::OpenCredits);
    assert!(matches!(game.phase(), GamePhase::Credits));
    game.dispatch_action(UiAction::ReturnToEnding);
    assert!(matches!(game.phase(), GamePhase::CampaignEnding));
    game.dispatch_action(UiAction::ContinueTheHall);
    assert!(matches!(game.phase(), GamePhase::TownOverview(_)));
    game.dispatch_action(UiAction::ReturnToMainMenu);
    let GamePhase::MainMenu(menu) = game.phase() else {
        panic!("return should open the main menu");
    };
    assert!(menu.campaign_complete);

    *game.game_state_mut() = None;
    let disk_menu = game.main_menu_state();
    assert!(disk_menu.campaign_complete);
    *game.phase_mut() = GamePhase::MainMenu(disk_menu);
    game.dispatch_action(UiAction::ContinueGame);
    assert!(matches!(game.phase(), GamePhase::TownOverview(_)));
    assert!(game
        .game_state()
        .and_then(|state| state.campaign_completion.as_ref())
        .is_some());

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(backup);
}
