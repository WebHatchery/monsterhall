use crate::data::GameData;
use crate::state::GameState;

/// Most recently catalogued named relics, newest first. Unknown ids from a mod
/// or removed content are skipped instead of turning the Journal into an error
/// screen; save validation still reports them during normal loading.
pub(super) fn relic_archive_lines(
    data: &GameData,
    game_state: &GameState,
    page: usize,
    limit: usize,
) -> Vec<String> {
    game_state
        .town
        .discovered_relic_ids
        .iter()
        .rev()
        .filter_map(|id| data.relics.relics.iter().find(|relic| relic.id == *id))
        .skip(page.saturating_mul(limit))
        .take(limit)
        .map(|relic| format!("{} — {}", relic.name, relic.description))
        .collect()
}

pub(super) fn discovered_relic_count(data: &GameData, game_state: &GameState) -> usize {
    game_state
        .town
        .discovered_relic_ids
        .iter()
        .filter(|id| data.relics.relics.iter().any(|relic| relic.id == **id))
        .count()
}

pub(super) fn relic_archive_page_count(discovered: usize, page_size: usize) -> usize {
    discovered.max(1).div_ceil(page_size.max(1))
}

pub(super) fn relic_archive_page_size(panel_width: f32) -> usize {
    if panel_width < 400.0 {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests;
