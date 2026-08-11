use super::*;

#[test]
fn expedition_policy_considers_every_player_stance() {
    let stance_ids = expedition_priority_options()
        .iter()
        .map(expedition_priority_id)
        .collect::<Vec<_>>();

    assert_eq!(
        stance_ids,
        [
            "balanced",
            "aggressive",
            "safe",
            "recovery_focused",
            "curiosity"
        ]
    );
}
