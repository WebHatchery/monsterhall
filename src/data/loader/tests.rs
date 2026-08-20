use super::*;

/// The shipped catalogs are only cross-checked at game startup, so a broken
/// reference between two JSON files would otherwise surface as a launch
/// failure rather than a red test. Every id content authors write lands here.
#[test]
fn shipped_data_catalogs_cross_reference_cleanly() {
    test_game_data()
        .validate()
        .expect("shipped assets/data catalogs should pass load-time validation");
}

#[test]
fn embedded_startup_config_uses_the_runtime_schema() {
    let config = load_embedded_config().expect("embedded startup config should deserialize");
    assert!(!config.title.is_empty());
    assert!(config
        .display
        .available_resolutions
        .iter()
        .any(|resolution| resolution.id == config.display.default_resolution_id));
}
