use super::{
    slot_for_key, ABYSS_FLOOR_KEYS, BUILDING_KEYS, DEEP_FLOOR_KEYS, FLOOR_KEYS, PATRON_KEYS,
    ROOM_KEYS,
};

#[test]
fn authored_thumbnail_slots_cover_each_catalogue_entry() {
    for (index, key) in ROOM_KEYS.iter().enumerate() {
        assert_eq!(slot_for_key(&ROOM_KEYS, key), Some(index));
    }
    for (index, key) in BUILDING_KEYS.iter().enumerate() {
        assert_eq!(slot_for_key(&BUILDING_KEYS, key), Some(index));
    }
    for (index, key) in FLOOR_KEYS.iter().enumerate() {
        assert_eq!(slot_for_key(&FLOOR_KEYS, key), Some(index));
    }
    for (index, key) in DEEP_FLOOR_KEYS.iter().enumerate() {
        assert_eq!(slot_for_key(&DEEP_FLOOR_KEYS, key), Some(index));
    }
    for (index, key) in ABYSS_FLOOR_KEYS.iter().enumerate() {
        assert_eq!(slot_for_key(&ABYSS_FLOOR_KEYS, key), Some(index));
    }
    for (index, key) in PATRON_KEYS.iter().enumerate() {
        assert_eq!(slot_for_key(&PATRON_KEYS, key), Some(index));
    }
}

#[test]
fn every_shipped_floor_has_authored_art() {
    let data = crate::support::test_game_data();
    let authored = FLOOR_KEYS
        .iter()
        .chain(DEEP_FLOOR_KEYS.iter())
        .chain(ABYSS_FLOOR_KEYS.iter())
        .copied()
        .collect::<std::collections::HashSet<_>>();

    assert_eq!(authored.len(), data.floors.floors.len());
    for floor in &data.floors.floors {
        assert!(
            authored.contains(floor.id.as_str()),
            "floor '{}' has no authored thumbnail",
            floor.id
        );
    }
}

#[test]
fn every_shipped_patron_has_authored_art() {
    let data = crate::support::test_game_data();
    assert_eq!(PATRON_KEYS.len(), data.patron_archetypes.archetypes.len());
    for archetype in &data.patron_archetypes.archetypes {
        assert!(
            PATRON_KEYS.contains(&archetype.id.as_str()),
            "patron archetype '{}' has no portrait",
            archetype.id
        );
    }
}

#[test]
fn unknown_thumbnail_keys_use_the_procedural_fallback() {
    assert_eq!(slot_for_key(&ROOM_KEYS, "room_added_later"), None);
    assert_eq!(slot_for_key(&BUILDING_KEYS, "building_added_later"), None);
    assert_eq!(slot_for_key(&FLOOR_KEYS, "floor_added_later"), None);
    assert_eq!(slot_for_key(&DEEP_FLOOR_KEYS, "floor_added_later"), None);
    assert_eq!(slot_for_key(&ABYSS_FLOOR_KEYS, "floor_added_later"), None);
    assert_eq!(slot_for_key(&PATRON_KEYS, "guest_added_later"), None);
}
