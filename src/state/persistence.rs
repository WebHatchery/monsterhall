//! Cross-platform persistence with durable app-data files on native and localStorage on web.

use crate::state::{AppSettings, SaveData};
use serde::{de::DeserializeOwned, Serialize};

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
    let (serialized, mut status) =
        load_raw_json_with_recovery(save_key, Some(current_save_version as u64))?;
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
    use macroquad_toolkit::persistence::{BackupChain, FileSaveStore};
    let path = native_path(save_key)?;
    let raw = serde_json::to_string(value).map_err(|error| error.to_string())?;
    let new_value: serde_json::Value =
        serde_json::from_str(&raw).map_err(|error| error.to_string())?;
    let maximum_version = new_value.get("version").and_then(|v| v.as_u64());
    BackupChain::new(
        path.to_string_lossy(),
        vec![backup_path(&path).to_string_lossy().into_owned()],
    )
    .save(&mut FileSaveStore, &raw, |raw| {
        validate_raw(raw, maximum_version)
    })?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn load_json<T: DeserializeOwned>(save_key: &str) -> Result<T, String> {
    let (serialized, _) = load_raw_json_with_recovery(save_key, None)?;
    serde_json::from_str(&serialized)
        .map_err(|error| format!("Failed to parse browser save key {save_key}: {error}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn load_json<T: DeserializeOwned>(save_key: &str) -> Result<T, String> {
    let (serialized, _) = load_raw_json_with_recovery(save_key, None)?;
    serde_json::from_str(&serialized).map_err(|error| {
        format!(
            "Could not parse settings '{}': {error}",
            display_native_path(save_key)
        )
    })
}

#[cfg(target_arch = "wasm32")]
fn load_raw_json(save_key: &str) -> Result<String, String> {
    macroquad_toolkit::persistence::load_string_key(TOOLKIT_GAME_NAME, save_key).or_else(|_| {
        macroquad_toolkit::wasm_storage::storage_get(save_key)
            .ok_or_else(|| "No legacy save".into())
    })
}
#[cfg(not(target_arch = "wasm32"))]
fn load_raw_json(save_key: &str) -> Result<String, String> {
    use macroquad_toolkit::persistence::{FileSaveStore, RawSaveStore};
    let path = native_path(save_key)?;
    for candidate in [&path, &backup_path(&path), &legacy_path(save_key)] {
        if let Some(raw) = FileSaveStore.read(&candidate.to_string_lossy())? {
            return Ok(raw);
        }
    }
    Err(format!("No save found for {save_key}"))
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
fn load_raw_json_with_recovery(
    save_key: &str,
    maximum_version: Option<u64>,
) -> Result<(String, SaveLoadStatus), String> {
    use macroquad_toolkit::persistence::{BackupChain, FileSaveStore, RawSaveStore, SaveSource};
    let path = native_path(save_key)?;
    let backup = backup_path(&path);
    let legacy = legacy_path(save_key);
    if !path.exists() && !backup.exists() && legacy != path && legacy.exists() {
        return import_legacy_file(&legacy, &path, maximum_version).map(|raw| {
            (
                raw,
                SaveLoadStatus {
                    imported_legacy_file: true,
                    ..SaveLoadStatus::default()
                },
            )
        });
    }
    let primary = path.to_string_lossy().into_owned();
    if let (Some(raw), Some(maximum)) = (FileSaveStore.read(&primary)?, maximum_version) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(found) = value.get("version").and_then(|v| v.as_u64()) {
                if found > maximum {
                    return Err(format!(
                        "Save version {found} is newer than supported version {maximum}."
                    ));
                }
            }
        }
    }
    let chain = BackupChain::new(&primary, vec![backup.to_string_lossy().into_owned()]);
    let recovered = chain
        .recover(&FileSaveStore, |raw| {
            validate_raw(raw, maximum_version)?;
            Ok(raw.to_owned())
        })
        .map_err(|issues| {
            issues
                .into_iter()
                .map(|issue| format!("{}: {}", issue.key, issue.error))
                .collect::<Vec<_>>()
                .join("; ")
                + ". Preserve both files before starting a new campaign."
        })?;
    let recovered_backup = matches!(recovered.source, SaveSource::Backup(_));
    if recovered_backup {
        FileSaveStore.write(&primary, &recovered.value)?;
    }
    Ok((
        recovered.value,
        SaveLoadStatus {
            recovered_backup,
            ..SaveLoadStatus::default()
        },
    ))
}

fn validate_raw(raw: &str, maximum_version: Option<u64>) -> Result<(), String> {
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|error| error.to_string())?;
    if let (Some(found), Some(maximum)) = (
        value.get("version").and_then(|v| v.as_u64()),
        maximum_version,
    ) {
        if found > maximum {
            return Err(format!(
                "Save version {found} is newer than supported version {maximum}."
            ));
        }
    }
    if maximum_version.is_some() {
        let migrated = migrate_renamed_content_ids(raw);
        serde_json::from_str::<SaveData>(&migrated).map_err(|error| error.to_string())?;
    }
    Ok(())
}
#[cfg(not(target_arch = "wasm32"))]
fn import_legacy_file(
    legacy: &std::path::Path,
    destination: &std::path::Path,
    maximum_version: Option<u64>,
) -> Result<String, String> {
    use macroquad_toolkit::persistence::{load_with_legacy_keys, FileSaveStore, RawSaveStore};
    let primary = destination.to_string_lossy();
    let legacy_key = legacy.to_string_lossy();
    let imported = load_with_legacy_keys(&mut FileSaveStore, &primary, &[&legacy_key], |raw| {
        validate_raw(raw, maximum_version)?;
        Ok(raw.to_owned())
    })?;
    let serialized = imported.value;
    let copied = FileSaveStore
        .read(&primary)?
        .ok_or("Imported save disappeared")?;
    if copied != serialized {
        return Err(format!(
            "Migrated save verification failed for '{}'. The original was retained.",
            destination.display()
        ));
    }
    Ok(copied)
}

#[cfg(target_arch = "wasm32")]
fn load_raw_json_with_recovery(
    save_key: &str,
    maximum_version: Option<u64>,
) -> Result<(String, SaveLoadStatus), String> {
    macroquad_toolkit::persistence::load_string_key_with_legacy(
        TOOLKIT_GAME_NAME,
        save_key,
        &[save_key],
        |raw| {
            validate_raw(raw, maximum_version)?;
            if maximum_version.is_none() {
                serde_json::from_str::<AppSettings>(raw).map_err(|error| error.to_string())?;
            }
            Ok(raw.to_owned())
        },
    )
    .map(|imported| {
        let imported_legacy_file = matches!(
            imported.source,
            macroquad_toolkit::persistence::LegacySource::Imported(_)
        );
        (
            imported.value,
            SaveLoadStatus {
                imported_legacy_file,
                ..SaveLoadStatus::default()
            },
        )
    })
}

#[cfg(test)]
mod tests;
