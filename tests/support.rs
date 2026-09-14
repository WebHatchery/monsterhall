//! Shared fixtures for Monsterhall's integration suites.

use monsterhall::data::GameData;

/// Load the same validated catalogue that the game uses at startup.
pub fn test_game_data() -> GameData {
    monsterhall::data::load_game_data_sync().expect("shipped game data should load")
}
