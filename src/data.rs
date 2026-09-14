//! Static game content definitions and JSON loading.

mod config_types;
pub mod depth_validation;
mod loader;
mod types;
mod ui_text;
pub mod validation;
mod validation_helpers;

pub use config_types::{
    CompanionSkillProgressionData, CompanionWorkHistoryProgressionData, ConditionEffectData,
    DayCycleConfigData, ResolutionOptionData, UpkeepBandData,
};
pub use loader::{load_embedded_config, load_game_data, load_game_data_sync};
pub use types::{
    BuildingData, ContractData, EggSpeciesEntryData, EventData, FloorHazardCountermeasureData,
    GameData, GuildRoomData, MissionData, PatronTierData, ResourceAmountData, SpeciesData,
    StatBlockData, TowerFloorData,
};
pub use ui_text::{ExpeditionPlanningUiText, UiTextData};
