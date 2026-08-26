//! Cross-platform persistence with durable app-data files on native and localStorage on web.

use crate::state::{AppSettings, SaveData};
use serde::{de::DeserializeOwned, Serialize};

#[cfg(target_arch = "wasm32")]
const TOOLKIT_GAME_NAME: &str = "monsterhall";

#[cfg(not(target_arch = "wasm32"))]
const TOOLKIT_GAME_NAME: &str = "monsterhall";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SaveLoadStatus {
    pub migrated_schema: bool,
    pub imported_legacy_file: bool,
    pub recovered_backup: bool,
}

pub fn save_game(save_key: &str, save_data: &SaveData) -> Result<(), String> {
    save_json(save_key, save_data)
}

/// Save version that first stored the renamed content ids. Saves written before
/// it still name species, rooms, buildings, traits, patron tiers and missions by
/// their pre-rename ids, which no longer resolve against the data catalogs.
const RENAMED_CONTENT_ID_SAVE_VERSION: u32 = 10;

/// Old id -> new id, applied to saves older than [`RENAMED_CONTENT_ID_SAVE_VERSION`].
/// Ids are matched as whole quoted JSON tokens, so companion names and prose are
/// never touched.
const RENAMED_CONTENT_IDS: &[(&str, &str)] = &[
    // species
    ("slime_girl", "slime_companion"),
    ("succu_slime", "residue_slime"),
    ("goblin_maid", "imp_runner"),
    ("harpy_hostess", "harpy_lookout"),
    ("lamia_binder", "lamia_routekeeper"),
    ("hellhound_bouncer", "minotaur_porter"),
    ("moth_priestess", "moth_archivist"),
    // guild rooms
    ("vanilla_suite", "common_room"),
    ("public_stage", "reception_hall"),
    // buildings
    ("warm_love_nest", "nursery_habitat"),
    ("silk_rope_forge", "forge_corner"),
    ("monster_kink_archive", "species_archive"),
    ("aftercare_lounge", "recovery_lounge"),
    ("luxury_room_renovation", "guild_room_renovation"),
    ("healing_hot_springs", "recovery_baths"),
    // traits
    ("submissive", "calming_presence"),
    ("dominant", "commanding"),
    ("greedy", "opportunistic"),
    ("feral_instinct", "sharp_instinct"),
    // patron tiers
    ("local_adventurers", "local_delvers"),
    ("wealthy_nobles", "guild_sponsors"),
    ("monster_diplomats", "frontier_factions"),
    // missions
    ("corruption_dive", "scout_route"),
    // renamed story flag
    ("first_slimegirl_hatched", "first_companion_hatched"),
];

pub fn load_compatible_save_data(
    save_key: &str,
    current_save_version: u32,
) -> Result<(SaveData, SaveLoadStatus), String> {
    let (serialized, mut status) = load_raw_json_with_recovery(save_key)?;
    let on_disk_version = macroquad_toolkit::persistence::peek_version_from_str(&serialized)?
        .and_then(|version| version.parse::<u32>().ok())
        .unwrap_or_default();

    if on_disk_version > current_save_version {
        return Err(format!(
            "Save version {on_disk_version} is newer than supported version {current_save_version}.",
        ));
    }

    let serialized = if on_disk_version < RENAMED_CONTENT_ID_SAVE_VERSION {
        migrate_renamed_content_ids(&serialized)
    } else {
        serialized
    };

    let mut save_data: SaveData = serde_json::from_str(&serialized)
        .map_err(|error| format!("Failed to parse {save_key}: {error}"))?;

    status.migrated_schema = save_data.version < current_save_version;
    if status.migrated_schema {
        save_data.version = current_save_version;
    }

    Ok((save_data, status))
}

fn migrate_renamed_content_ids(serialized: &str) -> String {
    let mut migrated = serialized.to_owned();
    for (old_id, new_id) in RENAMED_CONTENT_IDS {
        migrated = migrated.replace(&format!("\"{old_id}\""), &format!("\"{new_id}\""));
    }
    migrated
}

pub fn peek_save_version(save_key: &str) -> Result<Option<u32>, String> {
    let serialized = load_raw_json(save_key)?;
    macroquad_toolkit::persistence::peek_version_from_str(&serialized)?
        .map(|version| {
            version
                .parse::<u32>()
                .map_err(|error| format!("Invalid save version in {save_key}: {error}"))
        })
        .transpose()
}

pub fn save_exists(save_key: &str) -> bool {
    exists(save_key)
}

pub fn save_app_settings(settings_key: &str, settings: &AppSettings) -> Result<(), String> {
    save_json(settings_key, settings)
}

pub fn load_app_settings(settings_key: &str) -> Result<AppSettings, String> {
    load_json(settings_key)
}

pub fn settings_exist(settings_key: &str) -> bool {
    exists(settings_key)
}

#[cfg(target_arch = "wasm32")]
fn save_json<T: Serialize>(save_key: &str, value: &T) -> Result<(), String> {
    macroquad_toolkit::persistence::save_json_key(TOOLKIT_GAME_NAME, save_key, value)
        .map_err(|error| format!("Failed to write browser save key {save_key}: {error}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn save_json<T: Serialize>(save_key: &str, value: &T) -> Result<(), String> {
    let path = native_path(save_key)?;
    preserve_valid_backup(&path)?;
    macroquad_toolkit::persistence::save_json_atomic(&path, value).map_err(|error| {
        format!(
            "Could not save to '{}': {error}. Check that your Windows account can write to the app-data folder and that the disk has free space.",
            path.display()
        )
    })
}

#[cfg(target_arch = "wasm32")]
fn load_json<T: DeserializeOwned>(save_key: &str) -> Result<T, String> {
    let serialized = load_raw_json(save_key)?;
    serde_json::from_str(&serialized)
        .map_err(|error| format!("Failed to parse browser save key {save_key}: {error}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn load_json<T: DeserializeOwned>(save_key: &str) -> Result<T, String> {
    let (serialized, _) = load_raw_json_with_recovery(save_key)?;
    serde_json::from_str(&serialized).map_err(|error| {
        format!(
            "Could not parse settings '{}': {error}",
            display_native_path(save_key)
        )
    })
}

#[cfg(target_arch = "wasm32")]
fn load_raw_json(save_key: &str) -> Result<String, String> {
    let serialized = macroquad_toolkit::persistence::load_string_key(TOOLKIT_GAME_NAME, save_key)
        .or_else(|_| load_legacy_raw_browser_save(save_key))
        .map_err(|error| format!("Failed to load browser save key {save_key}: {error}"))?;
    if serialized.trim().is_empty() {
        return Err(format!("No browser save found for key '{save_key}'."));
    }
    Ok(serialized)
}

#[cfg(target_arch = "wasm32")]
fn load_legacy_raw_browser_save(save_key: &str) -> Result<String, String> {
    let serialized = macroquad_toolkit::wasm_storage::storage_get(save_key)
        .ok_or_else(|| format!("No legacy browser save found for key '{save_key}'."))?;
    if serialized.trim().is_empty() {
        return Err(format!(
            "No legacy browser save found for key '{save_key}'."
        ));
    }

    let _ =
        macroquad_toolkit::persistence::save_string_key(TOOLKIT_GAME_NAME, save_key, &serialized);
    Ok(serialized)
}

#[cfg(not(target_arch = "wasm32"))]
fn load_raw_json(save_key: &str) -> Result<String, String> {
    load_raw_json_with_recovery(save_key).map(|(serialized, _)| serialized)
}

#[cfg(target_arch = "wasm32")]
fn exists(save_key: &str) -> bool {
    load_raw_json(save_key).is_ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn exists(save_key: &str) -> bool {
    native_path(save_key)
        .map(|path| path.exists() || backup_path(&path).exists() || legacy_path(save_key).exists())
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn native_path(save_key: &str) -> Result<std::path::PathBuf, String> {
    let supplied = std::path::Path::new(save_key);
    if supplied.is_absolute()
        || supplied
            .parent()
            .is_some_and(|parent| !parent.as_os_str().is_empty())
    {
        return Ok(supplied.to_path_buf());
    }

    macroquad_toolkit::persistence::get_webhatchery_game_app_path(
        TOOLKIT_GAME_NAME,
        save_key,
        None,
    )
    .ok_or_else(|| {
        format!(
            "Could not locate the per-user app-data folder for {save_key}. Check that your Windows user profile is available."
        )
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn legacy_path(save_key: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(save_key)
}

#[cfg(not(target_arch = "wasm32"))]
fn backup_path(path: &std::path::Path) -> std::path::PathBuf {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("save.json");
    path.with_file_name(format!("{name}.bak"))
}

#[cfg(not(target_arch = "wasm32"))]
fn display_native_path(save_key: &str) -> String {
    native_path(save_key)
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| save_key.to_owned())
}

#[cfg(not(target_arch = "wasm32"))]
fn preserve_valid_backup(path: &std::path::Path) -> Result<(), String> {
    // A surviving backup with a missing primary is recovery material, not a
    // reason to prevent the next save. Leave it in place until a valid primary
    // exists to rotate on a later generation.
    if !path.exists() {
        return Ok(());
    }
    let current = std::fs::read_to_string(path)
        .map_err(|error| format!("Could not read existing save '{}': {error}", path.display()))?;
    if serde_json::from_str::<serde_json::Value>(&current).is_err() {
        return Ok(());
    }
    let backup = backup_path(path);
    macroquad_toolkit::persistence::save_string_atomic(&backup, &current).map_err(|error| {
        format!(
            "Could not update save backup '{}': {error}",
            backup.display()
        )
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn load_raw_json_with_recovery(save_key: &str) -> Result<(String, SaveLoadStatus), String> {
    let path = native_path(save_key)?;
    let mut status = SaveLoadStatus::default();

    if !path.exists() {
        let backup = backup_path(&path);
        let legacy = legacy_path(save_key);
        // Prefer the newest app-data generation over the older adjacent import.
        // Falling through lets the recovery branch below validate and restore
        // the backup exactly as it would for a corrupt primary.
        if !backup.exists() && legacy != path && legacy.exists() {
            let copied = import_legacy_file(&legacy, &path)?;
            status.imported_legacy_file = true;
            return Ok((copied, status));
        }
    }

    match std::fs::read_to_string(&path) {
        Ok(serialized) if serde_json::from_str::<serde_json::Value>(&serialized).is_ok() => {
            Ok((serialized, status))
        }
        Ok(_) | Err(_) => {
            let backup = backup_path(&path);
            let recovered = std::fs::read_to_string(&backup).map_err(|backup_error| {
                format!(
                    "Could not load save '{}', and backup '{}' was unavailable: {backup_error}. Restore the .bak file manually or start a new campaign.",
                    path.display(),
                    backup.display()
                )
            })?;
            serde_json::from_str::<serde_json::Value>(&recovered).map_err(|backup_error| {
                format!(
                    "Save '{}' and backup '{}' are both corrupt: {backup_error}. Preserve both files before starting a new campaign.",
                    path.display(),
                    backup.display()
                )
            })?;
            macroquad_toolkit::persistence::save_string_atomic(&path, &recovered).map_err(
                |error| {
                    format!(
                        "Backup '{}' is readable but could not be restored to '{}': {error}",
                        backup.display(),
                        path.display()
                    )
                },
            )?;
            status.recovered_backup = true;
            Ok((recovered, status))
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn import_legacy_file(
    legacy: &std::path::Path,
    destination: &std::path::Path,
) -> Result<String, String> {
    let serialized = std::fs::read_to_string(legacy)
        .map_err(|error| format!("Could not read legacy save '{}': {error}", legacy.display()))?;
    serde_json::from_str::<serde_json::Value>(&serialized).map_err(|error| {
        format!(
            "Legacy save '{}' is not valid JSON: {error}",
            legacy.display()
        )
    })?;
    macroquad_toolkit::persistence::save_string_atomic(destination, &serialized).map_err(
        |error| {
            format!(
                "Could not migrate '{}' to '{}': {error}. The original was retained.",
                legacy.display(),
                destination.display()
            )
        },
    )?;
    let copied = std::fs::read_to_string(destination).map_err(|error| {
        format!(
            "Could not verify migrated save '{}': {error}",
            destination.display()
        )
    })?;
    if copied != serialized {
        return Err(format!(
            "Migrated save verification failed for '{}'. The original was retained.",
            destination.display()
        ));
    }
    Ok(copied)
}

#[cfg(target_arch = "wasm32")]
fn load_raw_json_with_recovery(save_key: &str) -> Result<(String, SaveLoadStatus), String> {
    load_raw_json(save_key).map(|serialized| (serialized, SaveLoadStatus::default()))
}

#[cfg(test)]
mod tests;
