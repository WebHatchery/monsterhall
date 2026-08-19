use super::{slot_for_key, BUILDING_KEYS, FLOOR_KEYS, PATRON_KEYS, ROOM_KEYS};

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
    for (index, key) in PATRON_KEYS.iter().enumerate() {
        assert_eq!(slot_for_key(&PATRON_KEYS, key), Some(index));
    }
}

#[test]
fn unknown_thumbnail_keys_use_the_procedural_fallback() {
    assert_eq!(slot_for_key(&ROOM_KEYS, "room_added_later"), None);
    assert_eq!(slot_for_key(&BUILDING_KEYS, "building_added_later"), None);
    assert_eq!(slot_for_key(&FLOOR_KEYS, "floor_added_later"), None);
    assert_eq!(slot_for_key(&PATRON_KEYS, "guest_added_later"), None);
}
