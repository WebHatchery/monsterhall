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
