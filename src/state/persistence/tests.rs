use super::*;
use crate::state::{CampaignFailureState, GameState};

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

    let (save_data, was_migrated) =
        load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
            .expect("older save should migrate");

    assert!(was_migrated);
    assert_eq!(save_data.version, 12);
    assert_eq!(save_data.game_state.current_day, 4);
    assert!(save_data
        .game_state
        .town
        .constructed_building_ids
        .is_empty());
    assert!(!save_data.game_state.story_progress.first_special_guest_seen);
    assert!(save_data.game_state.town.discovered_relic_ids.is_empty());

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

    let (save_data, was_migrated) =
        load_compatible_save_data(path.to_str().expect("temp path should be utf-8"), 12)
            .expect("pre-rename save should migrate");

    assert!(was_migrated);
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
