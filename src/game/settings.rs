//! Internal settings module.

use super::*;
use crate::data::ResolutionOptionData;
use crate::ui::view_models::fill_template;

impl Game {
    pub(super) fn update_fullscreen(&mut self, fullscreen: bool) {
        let Some(settings) = &mut self.app_settings else {
            return;
        };

        settings.fullscreen = fullscreen;
        apply_display_settings(settings);
        self.persist_settings();
        self.last_error = None;
    }

    pub(super) fn update_resolution(&mut self, resolution_id: &str) {
        let Some(data) = self.data.as_ref() else {
            self.last_error = self
                .data
                .as_ref()
                .map(|data| data.ui_text.game_flow.data_unavailable_message.clone());
            return;
        };
        let Some(settings) = &mut self.app_settings else {
            return;
        };

        let Some(resolution) = data
            .config
            .display
            .available_resolutions
            .iter()
            .find(|entry| entry.id == resolution_id)
        else {
            self.last_error = Some(fill_template(
                &data.ui_text.game_flow.unknown_resolution_template,
                &[("{resolution}", resolution_id.to_owned())],
            ));
            return;
        };

        settings.resolution_id = resolution.id.clone();
        settings.resolution_width = resolution.width;
        settings.resolution_height = resolution.height;
        apply_display_settings(settings);
        self.persist_settings();
        self.last_error = None;
    }

    pub(super) fn persist_settings(&mut self) {
        let Some(settings) = self.app_settings.as_ref() else {
            return;
        };

        if let Err(message) = save_app_settings(self.settings_identifier(), settings) {
            self.last_error = Some(message);
        }
    }

    pub(super) fn save_identifier(&self) -> &str {
        self.data
            .as_ref()
            .map(|data| {
                #[cfg(target_arch = "wasm32")]
                {
                    data.config.persistence.web_storage_key.as_str()
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    data.config.persistence.native_save_path.as_str()
                }
            })
            .unwrap_or({
                #[cfg(target_arch = "wasm32")]
                {
                    "monsterhall.save"
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    "save.json"
                }
            })
    }

    pub(super) fn settings_identifier(&self) -> &str {
        self.data
            .as_ref()
            .map(|data| {
                #[cfg(target_arch = "wasm32")]
                {
                    data.config.persistence.web_settings_key.as_str()
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    data.config.persistence.native_settings_path.as_str()
                }
            })
            .unwrap_or({
                #[cfg(target_arch = "wasm32")]
                {
                    "monsterhall.settings"
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    "settings.json"
                }
            })
    }
}

pub(super) fn load_or_default_settings(data: &GameData) -> (AppSettings, Option<String>) {
    let settings_result = if settings_exist(settings_identifier_for_data(data)) {
        Some(load_app_settings(settings_identifier_for_data(data)))
    } else {
        None
    };

    let default_resolution = data
        .config
        .display
        .available_resolutions
        .iter()
        .find(|resolution| resolution.id == data.config.display.default_resolution_id)
        .unwrap_or_else(|| &data.config.display.available_resolutions[0]);

    let settings = match settings_result {
        Some(Ok(settings)) => settings,
        Some(Err(error)) => {
            return (
                AppSettings {
                    fullscreen: data.config.display.start_fullscreen,
                    resolution_id: default_resolution.id.clone(),
                    resolution_width: default_resolution.width,
                    resolution_height: default_resolution.height,
                },
                Some(fill_template(
                    &data.ui_text.game_flow.settings_load_failed_template,
                    &[("{error}", error)],
                )),
            );
        }
        None => {
            return (
                AppSettings {
                    fullscreen: data.config.display.start_fullscreen,
                    resolution_id: default_resolution.id.clone(),
                    resolution_width: default_resolution.width,
                    resolution_height: default_resolution.height,
                },
                None,
            );
        }
    };

    (
        reconcile_resolution_against(
            settings,
            &data.config.display.available_resolutions,
            default_resolution,
        ),
        None,
    )
}

/// A saved file is not automatically a usable one. `AppSettings` is
/// `#[serde(default)]`, so a truncated or older save deserializes with the size
/// fields at zero, and `apply_display_settings` would hand `0.0, 0.0` to
/// `request_new_screen_size`. A resolution dropped from `available_resolutions`
/// in a later patch is subtler: the window still opens, but the settings screen
/// highlights nothing, so the player cannot tell which mode is live.
///
/// Both fall back to the configured default rather than being trusted.
pub fn reconcile_resolution_against(
    mut settings: AppSettings,
    available: &[ResolutionOptionData],
    default_resolution: &ResolutionOptionData,
) -> AppSettings {
    let saved = available
        .iter()
        .find(|resolution| resolution.id == settings.resolution_id);

    match saved {
        // Trust the list's dimensions over the file's: they are the same value,
        // and only one of the two is guaranteed to still be current.
        Some(resolution) => {
            settings.resolution_width = resolution.width;
            settings.resolution_height = resolution.height;
        }
        None => {
            settings.resolution_id = default_resolution.id.clone();
            settings.resolution_width = default_resolution.width;
            settings.resolution_height = default_resolution.height;
        }
    }
    settings
}

pub(super) fn apply_display_settings(settings: &AppSettings) {
    set_fullscreen(settings.fullscreen);
    request_new_screen_size(
        settings.resolution_width as f32,
        settings.resolution_height as f32,
    );
}

pub(super) fn settings_identifier_for_data(data: &GameData) -> &str {
    #[cfg(target_arch = "wasm32")]
    {
        data.config.persistence.web_settings_key.as_str()
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        data.config.persistence.native_settings_path.as_str()
    }
}
