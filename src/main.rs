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

    let fullscreen = startup_config
        .as_ref()
        .map(|config| config.display.start_fullscreen)
        .unwrap_or(true);

    // While capturing, force a windowed, fixed-size framebuffer so screenshots
    // are deterministic (MONSTERHALL_WINDOW_WIDTH/HEIGHT override the config).
    let capturing = capture::capture_requested("MONSTERHALL");
    Conf {
        window_title: title,
        window_width: capture::env_i32("MONSTERHALL_WINDOW_WIDTH", width),
        window_height: capture::env_i32("MONSTERHALL_WINDOW_HEIGHT", height),
        fullscreen: fullscreen && !capturing,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad_toolkit::ui::ensure_default_ui_font().expect("toolkit UI font should load");
    macroquad_toolkit::ui::set_min_ui_font_size(18.0);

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
            capture::run_capture_once(&config, |_dt| {
                clear_background(dark::BACKGROUND);
                game.update();
                game.draw();
            })
            .await;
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
        clear_background(dark::BACKGROUND);
        game.update();
        game.draw();
        analytics.update(!matches!(
            game.phase(),
            monsterhall::state::GamePhase::Loading(_)
                | monsterhall::state::GamePhase::MainMenu(_)
                | monsterhall::state::GamePhase::CampaignEnding
                | monsterhall::state::GamePhase::Credits
        ));
        next_frame().await;
    }
}
