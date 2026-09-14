use super::*;
use monsterhall::state::{CampaignFailureState, GameState};

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn future_primary_survives_valid_backup_and_failed_save() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_future_protection_{}.json",
        std::process::id()
    ));
    let key = path.to_str().unwrap();
    let backup = backup_path(&path);
    let current = SaveData::new(12, GameState::default());
    std::fs::write(&backup, serde_json::to_string(&current).unwrap()).unwrap();
    let future = r#"{"version":99,"game_state":{"current_day":4}}"#;
    std::fs::write(&path, future).unwrap();
    assert!(load_compatible_save_data(key, 12).is_err());
    assert!(save_game(key, &current).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), future);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(backup).unwrap();
}

#[test]
fn legacy_validation_rejects_schema_before_copying() {
    assert!(validate_raw(r#"{"version":99}"#, Some(12)).is_err());
    assert!(validate_raw(r#"{"version":12,"game_state":"invalid"}"#, Some(12)).is_err());
    let save = SaveData::new(12, GameState::default());
    assert!(validate_raw(&serde_json::to_string(&save).unwrap(), Some(12)).is_ok());
}

#[test]
fn foreclosure_survives_a_save_round_trip() {
    let save = SaveData::new(
        12,
        GameState {
            current_day: 42,
            campaign_failure: Some(CampaignFailureState {
                day: 42,
                reason: "Monsterhall was foreclosed.".to_owned(),
            }),
            ..GameState::default()
        },
    );

    let encoded = serde_json::to_string(&save).expect("save should serialize");
    let restored: SaveData = serde_json::from_str(&encoded).expect("save should deserialize");

    assert_eq!(
        restored.game_state.campaign_failure,
        save.game_state.campaign_failure
    );
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn peek_save_version_reads_version_without_full_deserialize() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_save_version_{}.json",
        std::process::id()
    ));
    std::fs::write(
        &path,
        r#"{"version":2,"game_state":{"unexpected":"older schema"}}"#,
    )
    .expect("temp save should be writable");

    let version = peek_save_version(path.to_str().expect("temp path should be utf-8"))
        .expect("peek should parse");

    assert_eq!(version, Some(2));

    let _ = std::fs::remove_file(path);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn load_compatible_save_data_migrates_older_partial_save() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_save_migration_{}.json",
        std::process::id()
    ));
    std::fs::write(
            &path,
            r#"{
  "version": 7,
  "game_state": {
    "current_day": 4,
    "resources": { "gold": 55, "tower_materials": 12, "eggs": 1, "relics": 0, "arcane_residue": 5 },
    "town": { "unlocked_floor_ids": ["floor_1_slick_cellars"], "unlocked_species_ids": ["slime_girl"] },
    "story_progress": { "opening_step": "Complete", "first_client_completed": true }
  }
}"#,
        )
        .expect("temp save should be writable");

    let (save_data, status) =
        load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
            .expect("older save should migrate");

    assert!(status.migrated_schema);
    assert_eq!(save_data.version, 12);
    assert_eq!(save_data.game_state.current_day, 4);
    assert!(save_data
        .game_state
        .town
        .constructed_building_ids
        .is_empty());
    assert!(!save_data.game_state.story_progress.first_special_guest_seen);
    assert!(save_data.game_state.town.discovered_relic_ids.is_empty());
    assert!(save_data.game_state.campaign_completion.is_none());
    assert!(save_data
        .game_state
        .story_progress
        .completed_contract_template_ids
        .is_empty());
    assert!(save_data
        .game_state
        .story_progress
        .paid_debt_milestone_ids
        .is_empty());

    let _ = std::fs::remove_file(path);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn load_compatible_save_data_renames_pre_rename_content_ids() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_save_id_rename_{}.json",
        std::process::id()
    ));
    std::fs::write(
        &path,
        r#"{
  "version": 9,
  "game_state": {
    "current_day": 12,
    "resources": { "gold": 90, "tower_materials": 30, "eggs": 0, "relics": 0, "arcane_residue": 8 },
    "town": {
      "constructed_building_ids": ["aftercare_lounge"],
      "unlocked_room_ids": ["vanilla_suite", "public_stage"],
      "unlocked_floor_ids": ["floor_1_slick_cellars"],
      "unlocked_species_ids": ["slime_girl", "succu_slime"],
      "patron_tiers": ["wealthy_nobles"]
    },
    "monsters": [
      {
        "id": "monster_1",
        "name": "Dominant Kora",
        "species_id": "hellhound_bouncer",
        "trait_ids": ["dominant", "submissive"]
      }
    ]
  }
}"#,
    )
    .expect("temp save should be writable");

    let (save_data, status) =
        load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
            .expect("pre-rename save should migrate");

    assert!(status.migrated_schema);
    let town = &save_data.game_state.town;
    assert_eq!(town.constructed_building_ids, vec!["recovery_lounge"]);
    assert_eq!(
        town.unlocked_room_ids,
        vec!["common_room", "reception_hall"]
    );
    assert_eq!(
        town.unlocked_species_ids,
        vec!["slime_companion", "residue_slime"]
    );
    assert_eq!(town.patron_tiers, vec!["guild_sponsors"]);

    let monster = &save_data.game_state.monsters[0];
    assert_eq!(monster.species_id, "minotaur_porter");
    assert_eq!(monster.trait_ids, vec!["commanding", "calming_presence"]);
    // Prose and companion names are left alone: only whole quoted ids are rewritten.
    assert_eq!(monster.name, "Dominant Kora");

    let _ = std::fs::remove_file(path);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn save_keeps_previous_valid_generation_and_recovers_it() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_save_recovery_{}.json",
        std::process::id()
    ));
    let backup = backup_path(&path);
    let first = SaveData::new(
        12,
        GameState {
            current_day: 7,
            ..GameState::default()
        },
    );
    let second = SaveData::new(
        12,
        GameState {
            current_day: 8,
            ..GameState::default()
        },
    );

    save_game(path.to_str().expect("temp path should be utf-8"), &first)
        .expect("first save should work");
    save_game(path.to_str().expect("temp path should be utf-8"), &second)
        .expect("second save should create a backup");
    std::fs::write(&path, "{ interrupted").expect("test should corrupt primary");

    let (restored, status) =
        load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
            .expect("valid backup should recover");

    assert_eq!(restored.game_state.current_day, 7);
    assert!(status.recovered_backup);
    assert!(backup.exists());
    let restored_primary = std::fs::read_to_string(&path).expect("primary should be restored");
    assert!(serde_json::from_str::<SaveData>(&restored_primary).is_ok());

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(backup);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn surviving_backup_does_not_block_a_new_primary_save() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_save_missing_primary_{}.json",
        std::process::id()
    ));
    let backup = backup_path(&path);
    let save = |day| {
        SaveData::new(
            12,
            GameState {
                current_day: day,
                ..GameState::default()
            },
        )
    };
    save_game(path.to_str().expect("temp path should be utf-8"), &save(7))
        .expect("first generation should save");
    save_game(path.to_str().expect("temp path should be utf-8"), &save(8))
        .expect("second generation should create a backup");
    std::fs::remove_file(&path).expect("test should remove only the primary");

    save_game(path.to_str().expect("temp path should be utf-8"), &save(9))
        .expect("a surviving backup should not block a new primary");

    let (loaded, status) =
        load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
            .expect("new primary should load");
    assert_eq!(loaded.game_state.current_day, 9);
    assert!(!status.recovered_backup);
    assert!(
        backup.exists(),
        "the recovery generation should be retained"
    );

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(backup);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn corrupt_primary_and_backup_report_both_paths() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_save_double_corrupt_{}.json",
        std::process::id()
    ));
    let backup = backup_path(&path);
    std::fs::write(&path, "not json").expect("primary fixture should write");
    std::fs::write(&backup, "also not json").expect("backup fixture should write");

    let error = load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
        .expect_err("two corrupt generations should fail");

    assert!(error.contains(&path.display().to_string()));
    assert!(error.contains(&backup.display().to_string()));
    assert!(error.contains("Preserve both files"));

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(backup);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
// The fixture intentionally toggles read-only permissions to exercise the
// legacy import path on Windows.
#[allow(clippy::permissions_set_readonly_false)]
fn legacy_import_verifies_copy_and_retains_read_only_original() {
    let root =
        std::env::temp_dir().join(format!("monsterhall_legacy_import_{}", std::process::id()));
    let legacy = root.join("read_only_install").join("save.json");
    let destination = root.join("user_data_雪").join("save.json");
    std::fs::create_dir_all(legacy.parent().expect("legacy should have a parent"))
        .expect("fixture folder should write");
    std::fs::write(&legacy, r#"{"version":12,"game_state":{"current_day":9}}"#)
        .expect("legacy fixture should write");
    let mut permissions = std::fs::metadata(&legacy)
        .expect("legacy metadata should exist")
        .permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&legacy, permissions).expect("legacy should become read-only");

    let copied = import_legacy_file(&legacy, &destination, None).expect("import should succeed");

    assert!(legacy.exists(), "the legacy original must be retained");
    assert_eq!(
        copied,
        std::fs::read_to_string(&destination).expect("destination should read back")
    );
    let restored: SaveData = serde_json::from_str(&copied).expect("copy should deserialize");
    assert_eq!(restored.game_state.current_day, 9);

    let mut permissions = std::fs::metadata(&legacy)
        .expect("legacy metadata should remain")
        .permissions();
    #[cfg(windows)]
    permissions.set_readonly(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(permissions.mode() | 0o200);
    }
    std::fs::set_permissions(&legacy, permissions).expect("cleanup should restore permissions");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn bare_native_keys_resolve_outside_the_launch_directory() {
    let resolved = native_path("save.json").expect("app-data path should resolve");
    let launch_file = std::env::current_dir()
        .expect("current directory should resolve")
        .join("save.json");

    assert_ne!(resolved, launch_file);
    let normalized = resolved.to_string_lossy().replace('\\', "/");
    assert!(normalized.ends_with("WebHatchery/game_apps/monsterhall/save.json"));
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn newer_save_schema_is_rejected_without_rewriting_the_file() {
    let path = std::env::temp_dir().join(format!(
        "monsterhall_newer_save_{}.json",
        std::process::id()
    ));
    let serialized = r#"{"version":99,"game_state":{"current_day":4}}"#;
    std::fs::write(&path, serialized).expect("newer fixture should write");

    let error = load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
        .expect_err("newer save must be rejected");

    assert!(error.contains("newer than supported version 12"));
    assert_eq!(
        std::fs::read_to_string(&path).expect("rejected file should remain"),
        serialized
    );
    let _ = std::fs::remove_file(path);
}
