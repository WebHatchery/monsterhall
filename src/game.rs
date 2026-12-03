//! Top-level game coordinator and explicit phase transitions.

use macroquad::{
    prelude::{
        is_key_down, is_key_pressed, is_mouse_button_released, mouse_position, mouse_wheel,
        screen_width, KeyCode, MouseButton,
    },
    window::request_new_screen_size,
};

use crate::data::{load_game_data, GameData};
use crate::engine::{
    advance_opening_step, assign_monster_to_contract, assign_monster_to_expedition,
    assign_monster_to_idle, assign_monster_to_rest, assign_monster_to_room, build_first_room,
    clear_contract_assignment, configure_expedition_plan, convert_egg, create_new_game_state,
    debt_intro_status, decline_contract, hatch_selected_egg, initialize_first_debt, pay_debt_now,
    purchase_building, reconcile_game_state_after_load, refresh_contracts, release_monster,
    replace_monster_with_selected_egg, resolve_day, resolve_first_client, try_complete_campaign,
    validate_game_state_references,
};
use crate::state::{
    load_app_settings, load_compatible_save_data, peek_save_version, save_app_settings,
    save_exists, save_game, settings_exist, AppSettings, ContractDeskState, DayResultsState,
    ExpeditionPlanningState, ExpeditionPriority, GamePhase, GameState, GuildHallManagementState,
    HatcheryManagementState, JournalState, LoadingState, MainMenuState, MonsterProfileState,
    OpeningChapterState, OpeningChapterStep, SaveData, TownManagementState, TownOverviewState,
};
use crate::ui::{
    draw_campaign_ending, draw_contract_desk, draw_credits, draw_day_results,
    draw_expedition_planning, draw_guild_hall_management, draw_hatch_reveal,
    draw_hatchery_management, draw_journal, draw_loading_screen, draw_main_menu, draw_mobile_phase,
    draw_monster_profile, draw_opening_chapter, draw_settings_modal, draw_town_management,
    draw_town_overview, UiAction,
};

mod actions;
mod capture;
mod input;
mod navigation;
pub mod settings;
#[cfg(not(target_arch = "wasm32"))]
mod smoke;

use settings::{apply_display_settings, load_or_default_settings};

#[derive(Debug, Clone, PartialEq, Eq)]
enum PendingConfirmation {
    ReplaceSave,
    DeclineContract(String),
    ReleaseMonster(String),
}

fn town_building_group_id(category: &str) -> &str {
    match category {
        "project" | "prestige" => "projects",
        _ => "core",
    }
}

pub struct Game {
    data: Option<GameData>,
    phase: GamePhase,
    game_state: Option<GameState>,
    app_settings: Option<AppSettings>,
    is_settings_open: bool,
    settings_status: Option<String>,
    pending_action: Option<UiAction>,
    last_error: Option<String>,
    pending_confirmation: Option<PendingConfirmation>,
    /// Wall-clock seconds, sampled once per frame in `update`.
    ///
    /// `apply_action` used to call `get_time()` inline to stamp a hatch reveal,
    /// which panics without a macroquad window — so the whole opening chapter
    /// was undrivable from a test, and it is the sequence every new player hits
    /// first. Sampling it at the frame boundary makes the action layer a pure
    /// function of state, and the reveal's own animation still reads real time
    /// when it draws.
    now_seconds: f64,
}

impl Game {
    /// Build a coordinator around already-loaded data.
    ///
    /// The binary uses [`Game::new`] so startup can await the runtime loader;
    /// integration tests and headless tools use this seam to inject validated
    /// data without opening a window or touching a save file.
    pub fn from_data(data: GameData) -> Self {
        Self {
            data: Some(data),
            phase: GamePhase::Loading(LoadingState::new("Bootstrapping data catalogs")),
            game_state: None,
            app_settings: None,
            is_settings_open: false,
            settings_status: None,
            pending_action: None,
            last_error: None,
            pending_confirmation: None,
            now_seconds: 0.0,
        }
    }

    /// Dispatch an action as the UI layer would after drawing a frame.
    pub fn dispatch_action(&mut self, action: UiAction) {
        self.apply_action(action);
    }

    pub fn data(&self) -> Option<&GameData> {
        self.data.as_ref()
    }

    pub fn data_mut(&mut self) -> Option<&mut GameData> {
        self.data.as_mut()
    }

    pub fn phase(&self) -> &GamePhase {
        &self.phase
    }

    pub fn phase_mut(&mut self) -> &mut GamePhase {
        &mut self.phase
    }

    pub fn game_state(&self) -> Option<&GameState> {
        self.game_state.as_ref()
    }

    pub fn game_state_mut(&mut self) -> &mut Option<GameState> {
        &mut self.game_state
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    /// Clear the transient status error after a headless action sequence.
    pub fn clear_last_error(&mut self) {
        self.last_error = None;
    }

    pub async fn new() -> Self {
        let mut loading_state = LoadingState::new("Bootstrapping data catalogs");
        let data_result = load_game_data().await;

        let (data, app_settings, last_error) = match data_result {
            Ok(mut loaded_data) => {
                configure_capture_persistence(&mut loaded_data);
                #[cfg(not(target_arch = "wasm32"))]
                configure_release_smoke_persistence(&mut loaded_data);
                loading_state.mark_ready();
                let (settings, settings_warning) = load_or_default_settings(&loaded_data);
                // Saved display settings would override the fixed capture
                // window (fullscreen/resolution), breaking deterministic
                // screenshots — keep window_conf's size while capturing.
                if !macroquad_toolkit::capture::capture_requested("MONSTERHALL") {
                    apply_display_settings(&settings);
                }
                (Some(loaded_data), Some(settings), settings_warning)
            }
            Err(message) => {
                loading_state.set_error(message.clone());
                (None, None, Some(message))
            }
        };

        Self {
            data,
            phase: GamePhase::Loading(loading_state),
            game_state: None,
            app_settings,
            is_settings_open: false,
            settings_status: None,
            pending_action: None,
            last_error,
            pending_confirmation: None,
            now_seconds: 0.0,
        }
    }

    pub fn update(&mut self) {
        self.now_seconds = macroquad::time::get_time();
        if self.last_error.is_some() && is_mouse_button_released(MouseButton::Left) {
            self.last_error = None;
        }

        self.handle_mouse_wheel();
        self.handle_keyboard_shortcuts();

        if let Some(action) = self.pending_action.take() {
            self.apply_action(action);
        }

        self.update_phase();
    }

    /// React to the shared Escape menu.
    pub fn handle_menu(&mut self, event: macroquad_toolkit::menu::MenuEvent) {
        use macroquad_toolkit::menu::MenuEvent;
        match event {
            MenuEvent::ExitToMenu => self.apply_action(UiAction::ReturnToMainMenu),
            MenuEvent::Action("save") => self.apply_action(UiAction::SaveGame),
            MenuEvent::Action("window") => self.apply_action(UiAction::OpenSettings),
            MenuEvent::SettingsApplied(_) | MenuEvent::Action(_) => {}
        }
    }

    pub fn draw(&mut self) {
        let compact_view = screen_width() < 720.0;
        let base_action = if compact_view {
            draw_mobile_phase(crate::ui::MobilePhaseView {
                data: self.data.as_ref(),
                phase: &self.phase,
                game_state: self.game_state.as_ref(),
                last_error: self.last_error.as_deref(),
                settings_open: self.is_settings_open,
                app_settings: self.app_settings.as_ref(),
                settings_status: self.settings_status.as_deref(),
            })
        } else {
            match &self.phase {
                GamePhase::Loading(loading_state) => draw_loading_screen(
                    loading_state,
                    "Boot",
                    "Monsterhall",
                    "Loading game rules, content catalogs, and save metadata.",
                ),
                GamePhase::MainMenu(main_menu_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };

                    draw_main_menu(
                        data.config.title.as_str(),
                        &data.ui_text,
                        main_menu_state,
                        self.last_error.as_deref(),
                    )
                }
                GamePhase::OpeningChapter(opening_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_opening_chapter(
                        data,
                        opening_state,
                        game_state,
                        self.last_error.as_deref(),
                    )
                }
                GamePhase::TownOverview(town_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_town_overview(data, town_state, game_state, self.last_error.as_deref())
                }
                GamePhase::MonsterProfile(profile_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_monster_profile(
                        data,
                        profile_state,
                        game_state,
                        self.last_error.as_deref(),
                    )
                }
                GamePhase::TownManagement(town_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_town_management(data, town_state, game_state, self.last_error.as_deref())
                }
                GamePhase::ContractDesk(guest_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_contract_desk(data, guest_state, game_state, self.last_error.as_deref())
                }
                GamePhase::HatcheryManagement(chamber_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_hatchery_management(
                        data,
                        chamber_state,
                        game_state,
                        self.last_error.as_deref(),
                    )
                }
                GamePhase::Journal(journal_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_journal(data, journal_state, game_state, self.last_error.as_deref())
                }
                GamePhase::GuildHallManagement(guild_jobs_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_guild_hall_management(
                        data,
                        guild_jobs_state,
                        game_state,
                        self.last_error.as_deref(),
                    )
                }
                GamePhase::ExpeditionPlanning(expedition_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_expedition_planning(
                        data,
                        expedition_state,
                        game_state,
                        self.last_error.as_deref(),
                    )
                }
                GamePhase::HatchReveal(hatch_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    let Some(game_state) = self.game_state.as_ref() else {
                        return;
                    };

                    draw_hatch_reveal(data, hatch_state, game_state, self.last_error.as_deref())
                }
                GamePhase::DayResults(results_state) => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };

                    draw_day_results(data, results_state, self.last_error.as_deref())
                }
                GamePhase::CampaignEnding => {
                    let (Some(data), Some(game_state)) =
                        (self.data.as_ref(), self.game_state.as_ref())
                    else {
                        return;
                    };
                    draw_campaign_ending(data, game_state)
                }
                GamePhase::Credits => {
                    let Some(data) = self.data.as_ref() else {
                        return;
                    };
                    draw_credits(data)
                }
            }
        };

        let overlay_action = if self.is_settings_open && !compact_view {
            if let (Some(data), Some(app_settings)) =
                (self.data.as_ref(), self.app_settings.as_ref())
            {
                let status_message = self
                    .last_error
                    .as_deref()
                    .or(self.settings_status.as_deref());
                draw_settings_modal(
                    data,
                    app_settings,
                    status_message,
                    self.last_error.is_some(),
                )
            } else {
                None
            }
        } else {
            None
        };

        self.pending_action = overlay_action.or(base_action);
    }
}

fn configure_capture_persistence(data: &mut GameData) {
    if !macroquad_toolkit::capture::capture_requested("MONSTERHALL") {
        return;
    }
    data.config.persistence.autosave_enabled = false;

    #[cfg(not(target_arch = "wasm32"))]
    {
        let process_id = std::process::id();
        let save_path = std::env::var("MONSTERHALL_CAPTURE_SAVE_PATH")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| {
                std::env::temp_dir().join(format!("monsterhall_capture_{process_id}_save.json"))
            });
        let settings_path = std::env::var("MONSTERHALL_CAPTURE_SETTINGS_PATH")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| {
                std::env::temp_dir().join(format!("monsterhall_capture_{process_id}_settings.json"))
            });
        data.config.persistence.native_save_path = save_path.to_string_lossy().into_owned();
        data.config.persistence.native_settings_path = settings_path.to_string_lossy().into_owned();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn configure_release_smoke_persistence(data: &mut GameData) {
    let Ok(save_path) = std::env::var("MONSTERHALL_RELEASE_SMOKE_SAVE_PATH") else {
        return;
    };
    let settings_path = std::env::var("MONSTERHALL_RELEASE_SMOKE_SETTINGS_PATH")
        .unwrap_or_else(|_| format!("{save_path}.settings.json"));
    data.config.persistence.native_save_path = save_path;
    data.config.persistence.native_settings_path = settings_path;
}
