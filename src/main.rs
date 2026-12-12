//! Monsterhall desktop and WebGL entry point.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::colors::dark;

use monsterhall::{data::load_embedded_config, Game};

const WINDOW_TITLE: &str = "Monsterhall";
const WINDOW_WIDTH: i32 = 1920;
const WINDOW_HEIGHT: i32 = 1080;

fn window_conf() -> Conf {
    let startup_config = load_embedded_config().ok();
    let title = startup_config
        .as_ref()
        .map(|config| config.title.clone())
        .unwrap_or_else(|| WINDOW_TITLE.to_owned());

    // Automated runs build their window exactly like every other game's
    // capture: windowed, hidden from creation, never fullscreen.
    if automated_run() {
        return capture::capture_window_conf("MONSTERHALL", &title, WINDOW_WIDTH, WINDOW_HEIGHT);
    }

    let start_fullscreen = startup_config
        .as_ref()
        .is_none_or(|config| config.display.start_fullscreen);

    // Monsterhall supports exactly one presentation size. The saved shared
    // setting picks fullscreen at window creation, so the first frame is
    // already fullscreen instead of a desktop-clamped window. Browsers only
    // enter fullscreen from a user gesture.
    let fullscreen = !cfg!(target_arch = "wasm32") && startup_settings(start_fullscreen).fullscreen;

    Conf {
        window_title: title,
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        fullscreen,
        window_resizable: true,
        ..Default::default()
    }
}

/// Capture, release-smoke and explicitly headless runs. These must never
/// change the display mode: a fullscreen switch in a hidden window flashes the
/// desktop, and leaving fullscreen clamps the window to the work area.
fn automated_run() -> bool {
    capture::capture_requested("MONSTERHALL")
        || capture::headless::headless_requested("MONSTERHALL")
        || std::env::var_os("MONSTERHALL_RELEASE_SMOKE_STAGE").is_some()
}

/// Saved shared settings layered over Monsterhall's defaults.
fn startup_settings(start_fullscreen: bool) -> macroquad_toolkit::settings::GameSettings {
    let defaults = macroquad_toolkit::settings::GameSettings {
        fullscreen: start_fullscreen,
        ..Default::default()
    };
    macroquad_toolkit::settings::GameSettings::load_with_defaults("monsterhall", &defaults)
        .unwrap_or(defaults)
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad_toolkit::ui::ensure_default_ui_font().expect("toolkit UI font should load");
    macroquad_toolkit::ui::set_min_ui_font_size(18.0);
    monsterhall::ui::font_atlas::prepare_ui_font_atlas().expect("UI font atlas should prewarm");
    clear_background(dark::BACKGROUND);
    monsterhall::ui::font_atlas::draw_ui_font_atlas_warmup();
    next_frame().await;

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

    #[cfg(target_arch = "wasm32")]
    if let Some(scene) = web_capture_scene() {
        run_web_capture(&mut game, &scene).await;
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

/// Headless-browser capture (`scripts/capture_web.mjs`). The script runs the
/// WebGL build in headless Chrome with a throwaway profile and seeds this
/// localStorage key before the page loads, so no OS window ever exists.
#[cfg(target_arch = "wasm32")]
fn web_capture_scene() -> Option<String> {
    macroquad_toolkit::persistence::load_string_key("monsterhall", "capture_scene")
        .ok()
        .map(|scene| scene.trim().to_owned())
        .filter(|scene| !scene.is_empty())
}

/// Seed the scene through the same path as native captures, let it settle,
/// then publish a ready marker the script waits for before screenshotting.
#[cfg(target_arch = "wasm32")]
async fn run_web_capture(game: &mut Game, scene: &str) -> ! {
    const SETTLE_FRAMES: usize = 16;
    game.seed_capture_scene(scene);
    for _ in 0..SETTLE_FRAMES {
        frame(game);
        next_frame().await;
    }
    let _ = macroquad_toolkit::persistence::save_string_key("monsterhall", "capture_ready", scene);
    loop {
        frame(game);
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
    // Automated runs never touch fullscreen (see `automated_run`).
    let features = macroquad_toolkit::settings::SettingsFeatures {
        fullscreen: !automated_run(),
        ..Default::default()
    };
    menu::install_with_defaults("monsterhall", features, defaults);
    macroquad_toolkit::settings::set_menu_style(monsterhall::ui::theme::menu_style());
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
    if macroquad_toolkit::menu::is_open() {
        monsterhall::ui::art::draw_menu_frame();
    }
    while let Some(event) = macroquad_toolkit::menu::take_event() {
        game.handle_menu(event);
    }
}
