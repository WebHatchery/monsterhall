//! Runtime state, explicit phases, and persistence.

mod game_state;
pub mod persistence;

pub use game_state::{
    AppSettings, CampaignCompletionState, CampaignFailureState, CompanionJobState,
    CompanionSkillState, CompanionState, CompanionWorkHistoryState, ContractDeskState,
    ContractHistoryRequirementState, ContractSkillRequirementState, ContractState, ContractStatus,
    ContractView, DayResolutionSummary, DayResultsState, DebtResolution, DebtState,
    EggConversionKind, EggIncubationState, EggState, ExpeditionPlanningState, ExpeditionPriority,
    ExpeditionState, ExpeditionView, FloorSurveyState, GamePhase, GameState,
    GuildHallManagementState, HatchRevealReturn, HatchRevealState, HatcheryManagementState,
    JournalState, LoadingState, MainMenuState, MatchFilter, MonsterProfileState,
    OpeningChapterState, OpeningChapterStep, PlayerTownState, ResourcesState, SaveData,
    StoryProgressState, TownManagementState, TownOverviewState, TownSituationState,
    PREPARATION_FOCUS_LINEAGE_CONTROL, PREPARATION_FOCUS_REFINED_LINEAGE,
};
pub use persistence::{
    load_app_settings, load_compatible_save_data, peek_save_version, save_app_settings,
    save_exists, save_game, settings_exist,
};
