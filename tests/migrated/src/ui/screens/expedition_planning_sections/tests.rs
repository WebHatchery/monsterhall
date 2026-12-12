use super::*;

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
