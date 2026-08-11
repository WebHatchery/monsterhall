use super::*;

#[test]
fn every_icon_has_its_own_slot_in_the_sheet() {
    // `icon_index` is a hand-written arm per variant. A duplicated index
    // draws one icon in another's place with nothing to notice, and a gap
    // leaves a blank cell in the sheet that no icon ever reaches.
    let indices = UiIcon::ALL
        .iter()
        .map(|icon| icon_index(*icon))
        .collect::<Vec<_>>();

    let unique = indices
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(
        unique.len(),
        UiIcon::ALL.len(),
        "two icons share an atlas slot"
    );

    let highest = indices.iter().copied().max().unwrap_or_default() as usize;
    assert_eq!(
        highest,
        UiIcon::ALL.len() - 1,
        "atlas slots are not contiguous — highest index {highest} for {} icons",
        UiIcon::ALL.len()
    );
}
