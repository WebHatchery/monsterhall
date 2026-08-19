//! Floor list panel for expedition planning.
//!
//! The panel holds a fixed number of 40px rows, so a growing tower has to page
//! rather than overflow. The visible page is derived from the selected floor
//! instead of being stored, which keeps the screen stateless: selecting a floor
//! is already an action, and the window simply follows the selection.

use crate::data::TowerFloorData;
use crate::ui::actions::UiAction;
use crate::ui::core::{draw_body_text, primary_button, secondary_button, utility_button};
use crate::ui::theme;
use crate::ui::view_models::fill_template;

pub(super) const FLOOR_ROW_H: f32 = 40.0;
const FLOOR_ROW_BUTTON_H: f32 = 30.0;
const PAGER_BUTTON_W: f32 = 46.0;

/// Which slice of the unlocked floors the panel is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FloorListWindow {
    /// Index of the first floor drawn.
    pub(super) first_index: usize,
    /// How many floors are drawn.
    pub(super) visible_count: usize,
    /// Floors per page. Also the step the pager moves the selection by.
    pub(super) rows_per_page: usize,
    /// Whether a pager row is drawn beneath the floors.
    pub(super) needs_pager: bool,
}

impl FloorListWindow {
    /// `row_capacity` is how many rows physically fit in the panel. When every
    /// floor fits, the pager is skipped entirely and all rows go to floors —
    /// a three-floor tower looks exactly as it did before paging existed.
    pub(super) fn new(floor_count: usize, selected_index: usize, row_capacity: usize) -> Self {
        let row_capacity = row_capacity.max(1);

        if floor_count <= row_capacity {
            return Self {
                first_index: 0,
                visible_count: floor_count,
                rows_per_page: row_capacity,
                needs_pager: false,
            };
        }

        // The pager costs one row, leaving the rest for floors.
        let rows_per_page = (row_capacity - 1).max(1);
        let page = selected_index / rows_per_page;
        let first_index = page * rows_per_page;

        Self {
            first_index,
            visible_count: rows_per_page.min(floor_count - first_index),
            rows_per_page,
            needs_pager: true,
        }
    }

    fn has_previous(&self) -> bool {
        self.first_index > 0
    }

    fn has_next(&self, floor_count: usize) -> bool {
        self.first_index + self.visible_count < floor_count
    }

    /// Index the "previous page" control should select: the first floor of the
    /// page above, so repeated presses walk pages rather than single floors.
    fn previous_page_index(&self) -> usize {
        self.first_index.saturating_sub(self.rows_per_page)
    }

    /// Index the "next page" control should select, clamped to the last floor
    /// so a partial final page still lands somewhere real.
    fn next_page_index(&self, floor_count: usize) -> usize {
        (self.first_index + self.rows_per_page).min(floor_count.saturating_sub(1))
    }
}

/// How many floor rows fit between `first_row_y` and the bottom of the panel.
pub(super) fn floor_row_capacity(panel_y: f32, panel_h: f32, first_row_y: f32) -> usize {
    let available = panel_y + panel_h - first_row_y - 8.0;
    if available < FLOOR_ROW_H {
        return 1;
    }
    (available / FLOOR_ROW_H) as usize
}

/// Draws the floor rows plus, when the tower outgrows the panel, a pager.
/// Returns the selection intent for whichever control was pressed.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_floor_list(
    floors: &[&TowerFloorData],
    selected_floor_id: &str,
    window: FloorListWindow,
    depth_template: &str,
    range_template: &str,
    x: f32,
    first_row_y: f32,
    width: f32,
) -> Option<UiAction> {
    for offset in 0..window.visible_count {
        let index = window.first_index + offset;
        let Some(floor) = floors.get(index) else {
            break;
        };
        let y = first_row_y + offset as f32 * FLOOR_ROW_H;
        let is_selected = floor.id == selected_floor_id;
        let label = if is_selected {
            fill_template(
                depth_template,
                &[
                    ("{name}", floor.name.clone()),
                    ("{depth}", floor.depth.to_string()),
                ],
            )
        } else {
            floor.name.clone()
        };
        let pressed = if is_selected {
            primary_button(x, y, width, FLOOR_ROW_BUTTON_H, &label)
        } else {
            secondary_button(x, y, width, FLOOR_ROW_BUTTON_H, &label)
        };
        if pressed {
            return Some(UiAction::SelectExpeditionFloor(floor.id.clone()));
        }
    }

    if !window.needs_pager {
        return None;
    }

    let pager_y = first_row_y + window.visible_count as f32 * FLOOR_ROW_H;
    if window.has_previous() && utility_button(x, pager_y, PAGER_BUTTON_W, FLOOR_ROW_BUTTON_H, "<")
    {
        let index = window.previous_page_index();
        return floors
            .get(index)
            .map(|floor| UiAction::SelectExpeditionFloor(floor.id.clone()));
    }
    if window.has_next(floors.len())
        && utility_button(
            x + width - PAGER_BUTTON_W,
            pager_y,
            PAGER_BUTTON_W,
            FLOOR_ROW_BUTTON_H,
            ">",
        )
    {
        let index = window.next_page_index(floors.len());
        return floors
            .get(index)
            .map(|floor| UiAction::SelectExpeditionFloor(floor.id.clone()));
    }

    let range_label = fill_template(
        range_template,
        &[
            ("{first}", (window.first_index + 1).to_string()),
            (
                "{last}",
                (window.first_index + window.visible_count).to_string(),
            ),
            ("{total}", floors.len().to_string()),
        ],
    );
    draw_body_text(
        &range_label,
        x + PAGER_BUTTON_W + 10.0,
        pager_y + 20.0,
        15.0,
        theme::TEXT_MUTED,
    );

    None
}

pub(super) const MISSION_BUTTON_H: f32 = 24.0;
pub(super) const MISSION_GAP: f32 = 8.0;
const MISSION_MIN_BUTTON_W: f32 = 58.0;

/// How a floor's mission buttons are arranged inside the mission panel.
///
/// The buttons used to be one row, split evenly by mission count and clamped to
/// a 58px minimum. That silently overflowed the moment a floor offered five:
/// the clamp won, the row grew past the panel, and the last buttons drew across
/// the priority panel beside it. Floors carry up to six stances now, so the row
/// wraps and the panel is sized from the result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct MissionGrid {
    pub(super) columns: usize,
    pub(super) rows: usize,
    pub(super) button_w: f32,
}

impl MissionGrid {
    pub(super) fn new(mission_count: usize, inner_w: f32) -> Self {
        let mission_count = mission_count.max(1);
        // How many minimum-width buttons fit across, before deciding to wrap.
        let fitting =
            ((inner_w + MISSION_GAP) / (MISSION_MIN_BUTTON_W + MISSION_GAP)).floor() as usize;
        // Four columns is the readability ceiling. Six barely-minimum buttons
        // technically fit the panel but their labels do not, which made the
        // final floors paint mission names through one another.
        let columns = fitting.clamp(1, mission_count.min(4));
        let rows = mission_count.div_ceil(columns);
        // Spend the whole panel width on however many columns are actually used,
        // so a two-mission floor still draws two wide buttons.
        let button_w = ((inner_w - MISSION_GAP * (columns - 1) as f32) / columns as f32).max(1.0);

        Self {
            columns,
            rows,
            button_w,
        }
    }

    pub(super) fn cell(&self, index: usize) -> (f32, f32) {
        let column = index % self.columns;
        let row = index / self.columns;
        (
            column as f32 * (self.button_w + MISSION_GAP),
            row as f32 * (MISSION_BUTTON_H + MISSION_GAP),
        )
    }

    /// Panel height that holds every row, matching the old 58px for one row.
    pub(super) fn panel_height(&self) -> f32 {
        34.0 + self.rows as f32 * MISSION_BUTTON_H + (self.rows - 1) as f32 * MISSION_GAP
    }
}

#[cfg(test)]
mod tests;
