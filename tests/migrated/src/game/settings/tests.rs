use super::*;

fn options() -> Vec<ResolutionOptionData> {
    vec![
        ResolutionOptionData {
            id: "1280x720".to_owned(),
            width: 1280,
            height: 720,
            label: "1280 x 720".to_owned(),
        },
        ResolutionOptionData {
            id: "1920x1080".to_owned(),
            width: 1920,
            height: 1080,
            label: "1920 x 1080".to_owned(),
        },
    ]
}

/// The failure this guards: a settings file written before a field existed
/// deserializes to zero through `#[serde(default)]`, and the zero reaches
/// `request_new_screen_size` unchallenged.
#[test]
fn a_saved_size_of_zero_is_replaced_by_the_lists_own_dimensions() {
    let options = options();
    let saved = AppSettings {
        fullscreen: false,
        resolution_id: "1280x720".to_owned(),
        resolution_width: 0,
        resolution_height: 0,
    };

    let reconciled = reconcile_resolution_against(saved, &options, &options[1]);

    assert_eq!(reconciled.resolution_id, "1280x720");
    assert_eq!(
        (reconciled.resolution_width, reconciled.resolution_height),
        (1280, 720)
    );
}

/// A resolution dropped from `available_resolutions` leaves the settings
/// screen with nothing highlighted, so the player cannot see what is live.
#[test]
fn a_resolution_no_longer_offered_falls_back_to_the_configured_default() {
    let options = options();
    let saved = AppSettings {
        fullscreen: true,
        resolution_id: "800x600".to_owned(),
        resolution_width: 800,
        resolution_height: 600,
    };

    let reconciled = reconcile_resolution_against(saved, &options, &options[1]);

    assert_eq!(reconciled.resolution_id, "1920x1080");
    assert_eq!(
        (reconciled.resolution_width, reconciled.resolution_height),
        (1920, 1080)
    );
    assert!(
        reconciled.fullscreen,
        "unrelated preferences should survive"
    );
}
