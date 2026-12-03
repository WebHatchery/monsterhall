//! Monsterhall desktop and WebGL entry point.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::colors::dark;

use monsterhall::{data::load_embedded_config, Game};

const WINDOW_TITLE: &str = "Monsterhall";

fn window_conf() -> Conf {
    // Hand-built Conf means no automatic arming: without this the capture run
    // puts a full game window on the desktop for its whole duration.
    capture::headless::arm("MONSTERHALL");

    let startup_config = load_embedded_config().ok();
    let title = startup_config
        .as_ref()
        .map(|config| config.title.clone())
        .unwrap_or_else(|| WINDOW_TITLE.to_owned());

    let (width, height) = startup_config
        .as_ref()
        .and_then(|config| {
            config
                .display
                .available_resolutions
                .iter()
                .find(|resolution| resolution.id == config.display.default_resolution_id)
                .map(|resolution| (resolution.width as i32, resolution.height as i32))
        })
        .unwrap_or((1920, 1080));

    // While capturing, force a windowed, fixed-size framebuffer so screenshots
    // are deterministic (MONSTERHALL_WINDOW_WIDTH/HEIGHT override the config).
    Conf {
        window_title: title,
        window_width: capture::env_i32("MONSTERHALL_WINDOW_WIDTH", width),
        window_height: capture::env_i32("MONSTERHALL_WINDOW_HEIGHT", height),
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad_toolkit::ui::ensure_default_ui_font().expect("toolkit UI font should load");
    macroquad_toolkit::ui::set_min_ui_font_size(18.0);

    install_menu();
    let mut game = Game::new().await;

    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(stage) = std::env::var("MONSTERHALL_RELEASE_SMOKE_STAGE") {
        if let Err(message) = game.run_release_smoke(&stage) {
            eprintln!("Monsterhall release smoke failed: {message}");
            std::process::exit(1);
        }
        return;
    }

    // Screenshot harness: when MONSTERHALL_CAPTURE_PATH is set, render
    // deterministic frames, write a PNG, and exit. MONSTERHALL_CAPTURE_SCENE
    // picks which screen to photograph — without it the boot flow lands on the
    // main menu and every screen built since goes unseen.
    if let Some(configs) = capture::CaptureConfig::all_from_env("MONSTERHALL") {
        for config in configs {
            game.seed_capture_scene(&config.scene);
            capture::run_capture_once(&config, |_dt| frame(&mut game)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game);
        analytics.update(
            !macroquad_toolkit::menu::is_open()
                && !matches!(
                    game.phase(),
                    monsterhall::state::GamePhase::Loading(_)
                        | monsterhall::state::GamePhase::MainMenu(_)
                        | monsterhall::state::GamePhase::CampaignEnding
                        | monsterhall::state::GamePhase::Credits
                ),
        );
        next_frame().await;
    }
}

/// Shared settings page (volume, fullscreen) and Escape menu.
fn install_menu() {
    use macroquad_toolkit::menu::{self, PauseAction};
    let start_fullscreen = load_embedded_config()
        .map(|config| config.display.start_fullscreen)
        .unwrap_or(true);
    let defaults = macroquad_toolkit::settings::GameSettings {
        fullscreen: start_fullscreen,
        ..Default::default()
    };
    let features = macroquad_toolkit::settings::SettingsFeatures {
        fullscreen: true,
        ..Default::default()
    };
    menu::install_with_defaults("monsterhall", features, defaults);
    if capture::capture_requested("MONSTERHALL") {
        set_fullscreen(false);
    }
    menu::set_menu_actions(&[PauseAction {
        id: "window",
        label: "Window Size",
    }]);
    menu::set_pause_actions(&[PauseAction {
        id: "save",
        label: "Save Campaign",
    }]);
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game) {
    macroquad_toolkit::menu::set_in_game(!matches!(
        game.phase(),
        monsterhall::state::GamePhase::Loading(_)
            | monsterhall::state::GamePhase::MainMenu(_)
            | monsterhall::state::GamePhase::CampaignEnding
            | monsterhall::state::GamePhase::Credits
    ));
    if macroquad_toolkit::menu::begin_frame() {
        clear_background(dark::BACKGROUND);
        game.update();
        game.draw();
        macroquad_toolkit::menu::end_frame();
    }
    while let Some(event) = macroquad_toolkit::menu::take_event() {
        game.handle_menu(event);
    }
}
