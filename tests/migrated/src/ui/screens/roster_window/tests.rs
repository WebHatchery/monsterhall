use super::*;

/// The pager costs a pager's height, not a card row.
///
/// The rule this replaces gave the pager a whole row of cards. On the Town
/// Overview, whose card rows are 172px against a 34px pager, that spent an
/// entire row of three companions on one line of buttons — the panel showed
/// three of twenty and paged seven times with five sixths of itself empty.
#[test]
fn a_pager_costs_its_own_height_rather_than_a_row_of_cards() {
    let card_row_h = 172.0;
    // Four rows plus a pager's worth of slack, which is exactly what a panel
    // needs to draw four rows and a pager beneath them.
    let usable_h = card_row_h * 4.0 + PAGER_RESERVE_H;

    let paged = RosterWindow::from_panel(20, 0, usable_h, card_row_h, 3);
    assert_eq!(
        paged.card_rows(),
        4,
        "a {PAGER_RESERVE_H}px pager should cost its own height, not a {card_row_h}px card row"
    );
    assert_eq!(paged.page_size, 12);
    assert!(paged.needs_pager());

    // And a guild that fits still uses every row, pager or not.
    let unpaged = RosterWindow::from_panel(12, 0, card_row_h * 4.0, card_row_h, 3);
    assert_eq!(unpaged.visible_count, 12);
    assert!(!unpaged.needs_pager());
}

/// A guild that fits must render exactly as it did before paging existed.
#[test]
fn a_small_roster_shows_everybody_and_no_pager() {
    let window = RosterWindow::new(5, 0, 3, ROSTER_COLUMNS);

    assert_eq!(window.first_index, 0);
    assert_eq!(window.visible_count, 5);
    assert_eq!(window.page_count, 1);
    assert!(!window.needs_pager());
}

/// The bug this exists for: twenty companions against a panel that fits six.
#[test]
fn every_companion_is_reachable_on_some_page() {
    let roster_len = 20;
    let row_capacity = 3;
    let mut seen = std::collections::HashSet::new();

    let pages = RosterWindow::new(roster_len, 0, row_capacity, ROSTER_COLUMNS).page_count;
    for page in 0..pages {
        let window = RosterWindow::new(roster_len, page, row_capacity, ROSTER_COLUMNS);
        for index in window.first_index..window.first_index + window.visible_count {
            assert!(
                seen.insert(index),
                "companion {index} is drawn on more than one page"
            );
        }
    }

    assert_eq!(
        seen.len(),
        roster_len,
        "every companion in the guild must be assignable from some page"
    );
}

/// Paging past the end lands on the last page rather than an empty panel.
#[test]
fn an_out_of_range_page_clamps_to_the_last_one() {
    let window = RosterWindow::new(20, 99, 3, ROSTER_COLUMNS);

    assert_eq!(window.page, window.page_count - 1);
    assert!(window.visible_count > 0);
    assert!(window.first_index < 20);
}

/// Releasing companions shrinks the roster under the current page; the panel
/// must not go blank.
#[test]
fn a_shrinking_roster_never_shows_an_empty_page() {
    for roster_len in 1..=24 {
        let window = RosterWindow::new(roster_len, 3, 3, ROSTER_COLUMNS);
        assert!(
            window.visible_count > 0,
            "roster of {roster_len} showed nothing on page 3"
        );
        assert!(window.first_index + window.visible_count <= roster_len);
    }
}

/// Even the shortest panel pages rather than hiding the rest of the guild.
#[test]
fn a_one_row_panel_still_pages() {
    let window = RosterWindow::new(20, 0, 1, ROSTER_COLUMNS);

    assert_eq!(window.page_size, ROSTER_COLUMNS);
    assert!(window.needs_pager());
    assert_eq!(window.page_count, 10);
}

/// The panel has to grow a row when it draws a pager, or the pager lands on
/// top of the last card — the failure this project keeps shipping.
#[test]
fn a_paged_panel_reserves_room_for_its_pager() {
    let paged = RosterWindow::new(20, 0, 3, ROSTER_COLUMNS);
    let unpaged = RosterWindow::new(4, 0, 3, ROSTER_COLUMNS);

    let paged_h = roster_panel_height(&paged, 46.0, 104.0);
    let unpaged_h = roster_panel_height(&unpaged, 46.0, 104.0);

    assert!(paged.needs_pager() && !unpaged.needs_pager());
    assert!(
        paged_h > 46.0 + paged.card_rows() as f32 * 104.0,
        "a pager needs vertical room of its own"
    );
    assert_eq!(unpaged_h, 46.0 + 2.0 * 104.0);
}
