use super::*;

#[test]
fn compact_skill_legend_expands_every_authored_code() {
    let data = crate::support::test_game_data();
    let legend = skill_code_legend(&data);

    assert!(legend.starts_with(&data.ui_text.common.skills_legend_label));
    for entry in &data.ui_text.common.skills {
        assert!(
            legend.contains(&format!("{}={}", entry.code, entry.label)),
            "skill legend omitted {}",
            entry.id
        );
    }
}

#[test]
fn compact_history_legend_expands_every_authored_code() {
    let data = crate::support::test_game_data();
    let legend = work_history_code_legend_lines(&data).join(" ");

    assert!(legend.starts_with(&data.ui_text.common.history_legend_label));
    for entry in &data.ui_text.common.work_history {
        assert!(
            legend.contains(&format!("{}={}", entry.code, entry.label)),
            "work-history legend omitted {}",
            entry.id
        );
    }
}
