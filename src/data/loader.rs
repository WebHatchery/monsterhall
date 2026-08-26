//! JSON-backed data loading for game content catalogs.

use std::path::PathBuf;

use macroquad_toolkit::data_loader::{load_embedded_json_labeled, load_json_with_fallback_sync};

use super::config_types::GameConfigData;
use super::types::GameData;

pub fn load_embedded_config() -> Result<GameConfigData, String> {
    load_embedded_json_labeled(
        "assets/data/config.json",
        macroquad_toolkit::include_json_str!("../../assets/data/config.json"),
    )
}

pub async fn load_game_data() -> Result<GameData, String> {
    load_game_data_from_sources()
}

/// Load editable runtime catalogs when present, otherwise use the copies
/// embedded in the executable. The shared toolkit owns the platform-specific
/// source selection and diagnostics; this project owns its typed catalog.
fn load_game_data_from_sources() -> Result<GameData, String> {
    let data = GameData {
        config: load_json_with_fallback_sync(
            "assets/data/config.json",
            &[PathBuf::from("assets/data/config.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/config.json"),
        )?,
        ui_text: load_json_with_fallback_sync(
            "assets/data/ui_text.json",
            &[PathBuf::from("assets/data/ui_text.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/ui_text.json"),
        )?,
        debt_milestones: load_json_with_fallback_sync(
            "assets/data/debt_milestones.json",
            &[PathBuf::from("assets/data/debt_milestones.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/debt_milestones.json"),
        )?,
        patron_archetypes: load_json_with_fallback_sync(
            "assets/data/patron_archetypes.json",
            &[PathBuf::from("assets/data/patron_archetypes.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/patron_archetypes.json"),
        )?,
        contracts: load_json_with_fallback_sync(
            "assets/data/contracts.json",
            &[PathBuf::from("assets/data/contracts.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/contracts.json"),
        )?,
        patron_tiers: load_json_with_fallback_sync(
            "assets/data/patron_tiers.json",
            &[PathBuf::from("assets/data/patron_tiers.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/patron_tiers.json"),
        )?,
        missions: load_json_with_fallback_sync(
            "assets/data/missions.json",
            &[PathBuf::from("assets/data/missions.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/missions.json"),
        )?,
        mutations: load_json_with_fallback_sync(
            "assets/data/mutations.json",
            &[PathBuf::from("assets/data/mutations.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/mutations.json"),
        )?,
        story_events: load_json_with_fallback_sync(
            "assets/data/story_events.json",
            &[PathBuf::from("assets/data/story_events.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/story_events.json"),
        )?,
        monster_names: load_json_with_fallback_sync(
            "assets/data/monster_names.json",
            &[PathBuf::from("assets/data/monster_names.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/monster_names.json"),
        )?,
        species: load_json_with_fallback_sync(
            "assets/data/species.json",
            &[PathBuf::from("assets/data/species.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/species.json"),
        )?,
        buildings: load_json_with_fallback_sync(
            "assets/data/buildings.json",
            &[PathBuf::from("assets/data/buildings.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/buildings.json"),
        )?,
        floors: load_json_with_fallback_sync(
            "assets/data/floors.json",
            &[PathBuf::from("assets/data/floors.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/floors.json"),
        )?,
        relics: load_json_with_fallback_sync(
            "assets/data/relics.json",
            &[PathBuf::from("assets/data/relics.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/relics.json"),
        )?,
        traits: load_json_with_fallback_sync(
            "assets/data/traits.json",
            &[PathBuf::from("assets/data/traits.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/traits.json"),
        )?,
        guild_rooms: load_json_with_fallback_sync(
            "assets/data/guild_rooms.json",
            &[PathBuf::from("assets/data/guild_rooms.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/guild_rooms.json"),
        )?,
        events: load_json_with_fallback_sync(
            "assets/data/events.json",
            &[PathBuf::from("assets/data/events.json")],
            macroquad_toolkit::include_json_str!("../../assets/data/events.json"),
        )?,
    };

    data.validate()?;
    Ok(data)
}

/// The shipped catalogs, parsed straight from `assets/data/`. Shared by every
/// test that needs real content rather than a hand-built fixture.
#[cfg(test)]
pub(crate) fn test_game_data() -> GameData {
    load_game_data_from_sources().expect("shipped game data should load")
}

#[cfg(test)]
mod tests;
