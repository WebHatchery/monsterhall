use std::collections::HashSet;

use super::PORTRAIT_KEYS;

#[test]
fn every_species_uses_one_unique_embedded_portrait_pair() {
    let data = crate::support::test_game_data();
    let keys = PORTRAIT_KEYS.iter().copied().collect::<HashSet<_>>();

    assert_eq!(
        keys.len(),
        PORTRAIT_KEYS.len(),
        "portrait keys must be unique"
    );
    assert_eq!(keys.len(), data.species.species.len());
    for species in &data.species.species {
        assert!(
            keys.contains(species.portrait_key.as_str()),
            "{} uses unembedded portrait key '{}'",
            species.id,
            species.portrait_key
        );
    }
}
