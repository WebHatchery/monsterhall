//! UI phase and transient screen state.
//!
//! These values describe which visible screen is active and what temporary
//! selection or paging context it needs; persistent campaign models remain
//! in the parent module.

use serde::{Deserialize, Serialize};

use super::{DayResolutionSummary, EggState, ExpeditionPriority};

#[derive(Debug, Clone)]
pub enum GamePhase {
    Loading(LoadingState),
    MainMenu(MainMenuState),
    OpeningChapter(OpeningChapterState),
    TownOverview(TownOverviewState),
    MonsterProfile(MonsterProfileState),
    TownManagement(TownManagementState),
    ContractDesk(ContractDeskState),
    HatcheryManagement(HatcheryManagementState),
    Journal(JournalState),
    GuildHallManagement(GuildHallManagementState),
    ExpeditionPlanning(ExpeditionPlanningState),
    HatchReveal(HatchRevealState),
    DayResults(DayResultsState),
    CampaignEnding,
    Credits,
}

#[derive(Debug, Clone)]
pub struct LoadingState {
    pub status_message: String,
    pub is_ready: bool,
    pub error_message: Option<String>,
}

impl LoadingState {
    pub fn new(status_message: &str) -> Self {
        Self {
            status_message: status_message.to_owned(),
            is_ready: false,
            error_message: None,
        }
    }

    pub fn mark_ready(&mut self) {
        self.is_ready = true;
    }

    pub fn set_error(&mut self, error_message: String) {
        self.error_message = Some(error_message);
    }
}

#[derive(Debug, Clone)]
pub struct MainMenuState {
    pub has_save_file: bool,
    pub campaign_complete: bool,
}

impl MainMenuState {
    pub fn with_campaign_status(has_save_file: bool, campaign_complete: bool) -> Self {
        Self {
            has_save_file,
            campaign_complete,
        }
    }
}

#[derive(Debug, Clone)]
pub struct OpeningChapterState {
    pub step: OpeningChapterStep,
}

impl OpeningChapterState {
    pub fn new(step: OpeningChapterStep) -> Self {
        Self { step }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum OpeningChapterStep {
    #[default]
    Camp,
    Discovery,
    Incubation,
    Hatch,
    BuildRoom,
    FirstClient,
    Complete,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct StoryProgressState {
    pub opening_step: OpeningChapterStep,
    pub first_companion_hatched: bool,
    pub hatched_species_ids: Vec<String>,
    pub first_room_built: bool,
    pub first_client_completed: bool,
    pub first_creditor_visit_seen: bool,
    pub first_special_guest_seen: bool,
    pub completed_contract_template_ids: Vec<String>,
    pub paid_debt_milestone_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TownOverviewState {
    pub help_open: bool,
    pub status_message: String,
    /// Which page of the roster strip is showing. See
    /// [`ContractDeskState::roster_page`] — this one matters most, because the
    /// strip is the only route to a companion's profile and so to releasing her.
    pub roster_page: usize,
}

impl TownOverviewState {
    pub fn new(status_message: &str) -> Self {
        Self::with_roster_page(status_message, 0)
    }

    pub fn with_roster_page(status_message: &str, roster_page: usize) -> Self {
        Self {
            help_open: false,
            status_message: status_message.to_owned(),
            roster_page,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MonsterProfileState {
    pub selected_monster_id: String,
    pub status_message: String,
}

impl MonsterProfileState {
    pub fn new(selected_monster_id: String, status_message: &str) -> Self {
        Self {
            selected_monster_id,
            status_message: status_message.to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HatcheryManagementState {
    pub outcome: usize,
    pub selected_egg_id: Option<String>,
    pub selected_replacement_species_id: Option<String>,
    pub selected_replacement_monster_id: Option<String>,
    pub status_message: String,
    pub inventory_scroll: usize,
}

impl HatcheryManagementState {
    pub fn with_scroll(
        selected_egg_id: Option<String>,
        status_message: &str,
        inventory_scroll: usize,
    ) -> Self {
        Self {
            selected_egg_id,
            outcome: 0,
            selected_replacement_species_id: None,
            selected_replacement_monster_id: None,
            status_message: status_message.to_owned(),
            inventory_scroll,
        }
    }

    pub fn with_replacement(
        mut self,
        species_id: String,
        monster_id: String,
        status_message: &str,
    ) -> Self {
        self.selected_replacement_species_id = Some(species_id);
        self.selected_replacement_monster_id = Some(monster_id);
        self.status_message = status_message.to_owned();
        self
    }
}

#[derive(Debug, Clone)]
pub enum HatchRevealReturn {
    HatcheryManagement { inventory_scroll: usize },
    OpeningChapter { next_step: OpeningChapterStep },
}

#[derive(Debug, Clone)]
pub struct HatchRevealState {
    pub egg: EggState,
    pub monster_id: String,
    pub started_at_seconds: f64,
    pub return_to: HatchRevealReturn,
}

impl HatchRevealState {
    pub fn new(
        egg: EggState,
        monster_id: String,
        started_at_seconds: f64,
        return_to: HatchRevealReturn,
    ) -> Self {
        Self {
            egg,
            monster_id,
            started_at_seconds,
            return_to,
        }
    }

    pub fn elapsed_seconds(&self, now_seconds: f64) -> f32 {
        (now_seconds - self.started_at_seconds).max(0.0) as f32
    }

    pub fn is_complete(&self, now_seconds: f64) -> bool {
        self.elapsed_seconds(now_seconds) >= 2.2
    }
}

#[derive(Debug, Clone)]
pub struct JournalState {
    pub event_log_scroll: usize,
    pub relic_archive_page: usize,
}

impl JournalState {
    pub fn new(event_log_scroll: usize, relic_archive_page: usize) -> Self {
        Self {
            event_log_scroll,
            relic_archive_page,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GuildHallManagementState {
    pub selected_room_id: String,
    pub status_message: String,
    /// Which page of the Available column is showing. See
    /// [`ContractDeskState::roster_page`].
    pub roster_page: usize,
}

impl GuildHallManagementState {
    pub fn with_roster_page(
        selected_room_id: String,
        status_message: &str,
        roster_page: usize,
    ) -> Self {
        Self {
            selected_room_id,
            status_message: status_message.to_owned(),
            roster_page,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TownManagementState {
    pub inspecting: bool,
    pub selected_building_id: String,
    pub selected_group_id: String,
    pub status_message: String,
}

impl TownManagementState {
    pub fn with_group(
        selected_building_id: String,
        selected_group_id: String,
        status_message: &str,
    ) -> Self {
        Self {
            inspecting: false,
            selected_building_id,
            selected_group_id,
            status_message: status_message.to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ContractDeskState {
    pub selected_request_id: Option<String>,
    pub status_message: String,
    /// Which page of the roster the candidate panel is showing.
    ///
    /// Both roster panels drew a flat `.take(6)` against a population cap of 20,
    /// so fourteen companions could not be assigned to anything at all once the
    /// guild filled up. This is phase state like `inventory_scroll` — never
    /// persisted, and carried across a phase rebuild so assigning somebody does
    /// not throw the player back to page one.
    pub roster_page: usize,
}

impl ContractDeskState {
    pub fn with_roster_page(
        selected_request_id: Option<String>,
        status_message: &str,
        roster_page: usize,
    ) -> Self {
        Self {
            selected_request_id,
            status_message: status_message.to_owned(),
            roster_page,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExpeditionPlanningState {
    pub inspecting: bool,
    pub selected_floor_id: String,
    pub selected_mission_id: String,
    pub priority: ExpeditionPriority,
    pub status_message: String,
    /// Which page of the roster the team panel is showing. See
    /// [`ContractDeskState::roster_page`].
    pub roster_page: usize,
}

impl ExpeditionPlanningState {
    pub fn with_roster_page(
        selected_floor_id: String,
        selected_mission_id: String,
        priority: ExpeditionPriority,
        status_message: &str,
        roster_page: usize,
    ) -> Self {
        Self {
            inspecting: false,
            selected_floor_id,
            selected_mission_id,
            priority,
            status_message: status_message.to_owned(),
            roster_page,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DayResultsState {
    pub summary: DayResolutionSummary,
}

impl DayResultsState {
    pub fn new(summary: DayResolutionSummary) -> Self {
        Self { summary }
    }
}
