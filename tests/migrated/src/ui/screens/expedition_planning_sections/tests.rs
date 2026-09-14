use super::*;

#[test]
fn four_missions_still_draw_as_one_row() {
    let grid = MissionGrid::new(4, 268.0);

    assert_eq!(grid.rows, 1);
    assert_eq!(grid.columns, 4);
    assert_eq!(grid.panel_height(), 58.0);
}

#[test]
fn a_sixth_mission_wraps_instead_of_leaving_the_panel() {
    let grid = MissionGrid::new(6, 268.0);

    assert_eq!(grid.columns, 4);
    assert_eq!(grid.rows, 2);
    let (offset_x, _) = grid.cell(grid.columns - 1);
    assert!(
        offset_x + grid.button_w <= 268.0,
        "last button in a row ends at {}, panel is 268 wide",
        offset_x + grid.button_w
    );
}

#[test]
fn every_mission_stays_inside_the_panel_at_any_count() {
    for count in 1..=8 {
        let grid = MissionGrid::new(count, 268.0);
        for index in 0..count {
            let (offset_x, offset_y) = grid.cell(index);
            assert!(
                offset_x + grid.button_w <= 268.0 + f32::EPSILON,
                "mission {index} of {count} overflows the panel width"
            );
            assert!(
                offset_y + MISSION_BUTTON_H <= grid.panel_height() - 34.0 + f32::EPSILON,
                "mission {index} of {count} overflows the panel height"
            );
        }
    }
}

#[test]
fn a_narrow_panel_still_draws_one_readable_column() {
    let grid = MissionGrid::new(4, 40.0);

    assert_eq!(grid.columns, 1);
    assert_eq!(grid.rows, 4);
}

#[test]
fn every_floor_is_drawn_when_the_tower_fits_the_panel() {
    let window = FloorListWindow::new(3, 0, 6);

    assert!(!window.needs_pager);
    assert_eq!(window.first_index, 0);
    assert_eq!(window.visible_count, 3);
}

#[test]
fn a_full_panel_still_skips_the_pager() {
    let window = FloorListWindow::new(6, 5, 6);

    assert!(!window.needs_pager);
    assert_eq!(window.visible_count, 6);
}

/// The regression this whole module exists for: the panel used to draw
/// `take(4)`, so floors past the fourth were unreachable.
#[test]
fn a_thirty_five_floor_tower_can_reach_its_deepest_floor() {
    let capacity = 6;
    let deepest = 34;
    let window = FloorListWindow::new(35, deepest, capacity);

    assert!(window.needs_pager);
    assert!(window.first_index <= deepest);
    assert!(
        deepest < window.first_index + window.visible_count,
        "the selected floor must be inside the drawn window"
    );
}

#[test]
fn the_window_follows_the_selection_across_pages() {
    let capacity = 6;
    // 5 floors per page once the pager takes a row.
    assert_eq!(FloorListWindow::new(35, 0, capacity).first_index, 0);
    assert_eq!(FloorListWindow::new(35, 4, capacity).first_index, 0);
    assert_eq!(FloorListWindow::new(35, 5, capacity).first_index, 5);
    assert_eq!(FloorListWindow::new(35, 32, capacity).first_index, 30);
}

#[test]
fn a_partial_last_page_never_draws_past_the_final_floor() {
    // A 23-floor fixture leaves three entries on its final five-row page.
    let window = FloorListWindow::new(23, 22, 6);

    assert_eq!(window.first_index, 20);
    assert_eq!(window.visible_count, 3);
    assert!(!window.has_next(23));
    assert!(window.has_previous());
}

#[test]
fn paging_steps_a_whole_page_and_clamps_at_both_ends() {
    let window = FloorListWindow::new(35, 12, 6);

    assert_eq!(window.first_index, 10);
    assert_eq!(window.previous_page_index(), 5);
    assert_eq!(window.next_page_index(35), 15);

    let first_page = FloorListWindow::new(35, 0, 6);
    assert!(!first_page.has_previous());
    assert_eq!(first_page.previous_page_index(), 0);

    let last_page = FloorListWindow::new(35, 34, 6);
    assert!(!last_page.has_next(35));
    assert_eq!(last_page.next_page_index(35), 34);
}

/// A panel too short for even one row must still draw one, not divide by
/// zero or silently show nothing.
#[test]
fn a_cramped_panel_still_draws_a_row() {
    let window = FloorListWindow::new(35, 7, 1);

    assert_eq!(window.rows_per_page, 1);
    assert_eq!(window.visible_count, 1);
    assert_eq!(window.first_index, 7);
}

#[test]
fn row_capacity_counts_only_rows_that_fit_the_panel() {
    // Panel spans y=92..386, rows start at 134 -> 244px of usable run.
    assert_eq!(floor_row_capacity(92.0, 294.0, 134.0), 6);
    // A panel with no room below the first row still reports one.
    assert_eq!(floor_row_capacity(92.0, 40.0, 134.0), 1);
}
