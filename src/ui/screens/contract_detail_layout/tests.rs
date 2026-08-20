use super::*;

#[test]
fn compact_requirements_fit_the_1280_detail_panel() {
    let layout = ContractDetailResponsiveLayout::new(922.0);
    let used_width = layout.requirement_offset + layout.quality_offset() + layout.quality_width;
    let metric_end = 922.0 - layout.metric_offset + 340.0;

    assert!(layout.compact);
    assert!(used_width <= 922.0, "compact badges use {used_width}px");
    assert!(metric_end <= 922.0, "compact metrics end at {metric_end}px");
    assert!(layout.assigned_offset + layout.assigned_width < 574.0);
}

#[test]
fn wide_layout_keeps_full_badge_widths() {
    let layout = ContractDetailResponsiveLayout::new(1_562.0);

    assert!(!layout.compact);
    assert_eq!(layout.species_width, 148.0);
    assert_eq!(layout.skill_width, 180.0);
    assert_eq!(layout.chain_width, 430.0);
    assert_eq!(layout.metric_offset, 508.0);
    let metric_end = 1_562.0 - layout.metric_offset + 340.0;
    let room_thumbnail_start = 1_562.0 - 148.0;
    assert!(metric_end <= room_thumbnail_start);
}
