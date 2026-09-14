use super::*;
use crate::support::test_game_data;

/// The star ladder runs to five and this label capped it at three, so a
/// rank-4 and a rank-5 companion both read "3 star" — on the contract desk,
/// the hatchery, the profile and the hatch reveal, which is every place the
/// game names a calibre. A grade-17 egg that hatches an escort earning ten
/// times a rank-1 looked exactly like a middling one on the screen where
/// the player chooses whether to hatch it, sell it or refine it.
#[test]
fn every_rank_the_ladder_can_reach_names_itself() {
    let data = test_game_data();
    let top = monsterhall::engine::max_quality_rank(&data.config.day_cycle);

    for rank in 1..=top {
        assert_eq!(
            quality_label(&data, rank),
            format!("{rank} star"),
            "rank {rank} of {top} should name itself"
        );
    }
}
