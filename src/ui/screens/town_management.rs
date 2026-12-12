//! Selected construction and its consequences.
use crate::{
    data::{BuildingData, GameData},
    state::{GameState, TownManagementState},
    ui::{
        actions::UiAction,
        art::{draw_backdrop, draw_building_thumbnail, BackdropKind},
        chrome::{draw_screen_title, draw_standard_gameplay_footer, draw_top_utility_bar},
        core::{draw_body_text_in_box, primary_button, secondary_button},
        layout, theme,
        view_models::{
            building_decision_summary, format_resource_cost, projects_status_line,
            BuildingDecisionSummary,
        },
    },
};
use macroquad::prelude::*;
fn building_group_id(category: &str) -> &str {
    match category {
        "project" | "prestige" => "projects",
        _ => "core",
    }
}

pub fn draw_town_management(
    data: &GameData,
    state: &TownManagementState,
    game: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::TownManagement);
    let t = &data.ui_text.town_management;
    let footer = screen_height() - layout::FOOTER_H - layout::FOOTER_BOTTOM_MARGIN;
    draw_screen_title(&t.title, None);
    if let Some(a) = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu) {
        return Some(a);
    }
    let group = state.selected_group_id.as_str();
    let buildings = data
        .buildings
        .buildings
        .iter()
        .filter(|b| building_group_id(&b.category) == group)
        .collect::<Vec<_>>();
    let selected = buildings
        .iter()
        .find(|b| b.id == state.selected_building_id)
        .or_else(|| buildings.first())?;
    for (x, label, id) in [
        (24., &t.core_tab_label, "core"),
        (190., &t.projects_tab_label, "projects"),
    ] {
        let button = if id == group {
            primary_button
        } else {
            secondary_button
        };
        if button(x, 86., 158., 42., label) {
            return Some(UiAction::SelectTownBuildingGroup(id.into()));
        }
    }
    if let Some(action) = building_list(&buildings, selected) {
        return Some(action);
    }
    if group == "projects" {
        let y = 142. + buildings.len() as f32 * 48.;
        draw_rectangle(
            24.,
            y,
            324.,
            200.,
            Color {
                a: 0.82,
                ..theme::PANEL_0
            },
        );
        draw_body_text_in_box(
            &projects_status_line(data, game),
            38.,
            y + 12.,
            296.,
            180.,
            16.,
            theme::TEXT_BODY,
        );
    }
    if let Some(a) = details(data, game, state, selected) {
        return Some(a);
    }
    if let Some(msg) = last_error.or_else(|| {
        (state.status_message != data.ui_text.game_flow.town_growth_review_message)
            .then_some(state.status_message.as_str())
    }) {
        draw_body_text_in_box(
            msg,
            380.,
            footer - 52.,
            screen_width() - 420.,
            50.,
            16.,
            if last_error.is_some() {
                theme::DANGER
            } else {
                theme::GOLD
            },
        );
    }
    draw_standard_gameplay_footer(
        data,
        24.,
        footer,
        screen_width() - 48.,
        Some(UiAction::OpenTownManagement),
    )
}

fn details(
    data: &GameData,
    game: &GameState,
    state: &TownManagementState,
    b: &BuildingData,
) -> Option<UiAction> {
    let t = &data.ui_text.town_management;
    let summary = building_decision_summary(data, game, b);
    let h = screen_height() - layout::FOOTER_H - layout::FOOTER_BOTTOM_MARGIN - 164.;
    let art = draw_illustration(b, h);
    if macroquad_toolkit::input::was_clicked(art.x, art.y, art.w, art.h) {
        return Some(UiAction::ToggleInspection);
    }
    let x = art.x + art.w + 32.;
    let tw = screen_width() - x - 40.;
    let roomy = h >= 620. && tw >= 580.;
    let body = if roomy { 21. } else { 17. };
    let status_y = draw_heading(b, summary.build_count, Rect::new(x, 100., tw, h), roomy);
    let (needs, effects) = decision_text(data, &summary);
    draw_body_text_in_box(&needs, x, status_y, tw, 54., body, summary.status_color);
    let effect_y = status_y + if roomy { 74. } else { 54. };
    let cost_y = effect_y + if roomy { 156. } else { 150. };
    draw_body_text_in_box(
        if state.inspecting {
            &b.description
        } else {
            &effects
        },
        x,
        effect_y,
        tw,
        cost_y - effect_y,
        body,
        theme::TEXT_BODY,
    );
    let actions_y = cost_y + if roomy { 82. } else { 60. };
    let button_w = (tw * 0.46).min(224.);
    if secondary_button(
        x,
        actions_y,
        button_w,
        48.,
        if state.inspecting {
            &data.ui_text.common.close_inspection
        } else {
            &data.ui_text.common.inspect_button
        },
    ) {
        return Some(UiAction::ToggleInspection);
    }
    if summary.status_label != t.built_out_label {
        draw_body_text_in_box(
            &format_resource_cost(&data.ui_text, &b.cost),
            x,
            cost_y,
            tw,
            actions_y - cost_y,
            body + 2.,
            if summary.can_afford {
                theme::GOLD
            } else {
                theme::WARNING
            },
        );
        if summary.can_afford
            && summary.missing_prerequisite_names.is_empty()
            && !state.inspecting
            && primary_button(
                x + button_w + 12.,
                actions_y,
                button_w,
                48.,
                &t.build_selected_button,
            )
        {
            return Some(UiAction::PurchaseBuilding(b.id.clone()));
        }
    }
    None
}

fn draw_illustration(b: &BuildingData, h: f32) -> Rect {
    let w = screen_width() - 420.;
    let art = (w * 0.46).min(h - 24.);
    draw_rectangle(
        364.,
        86.,
        w + 32.,
        h + 28.,
        Color {
            a: 0.82,
            ..theme::PANEL_0
        },
    );
    let top = 100. + (h - art) * 0.5;
    draw_building_thumbnail(b, 380., top, art, art);
    Rect::new(380., top, art, art)
}

fn decision_text(data: &GameData, summary: &BuildingDecisionSummary) -> (String, String) {
    let t = &data.ui_text.town_management;
    let needs = if summary.missing_prerequisite_names.is_empty() {
        summary.status_label.clone()
    } else {
        format!(
            "{} {}",
            t.requires_label,
            summary.missing_prerequisite_names.join(", ")
        )
    };
    let effects = summary
        .effect_lines
        .iter()
        .chain(&summary.unlock_labels)
        .filter(|s| **s != data.ui_text.common.none_label)
        .cloned()
        .collect::<Vec<_>>()
        .join("   ·   ");
    (needs, effects)
}

fn draw_heading(b: &BuildingData, count: usize, column: Rect, roomy: bool) -> f32 {
    let Rect { x, w: tw, h, .. } = column;
    let y = column.y + (h - 460.).max(0.) * 0.35;
    draw_body_text_in_box(
        &format!("{}   {}/{}", b.name, count, b.build_limit),
        x,
        y,
        tw,
        54.,
        if roomy { 32. } else { 23. },
        theme::TEXT_STRONG,
    );
    let quote_h = if roomy { 92. } else { 68. };
    draw_body_text_in_box(
        &format!("“{}”", b.guild_comment),
        x,
        y + 54.,
        tw,
        quote_h,
        if roomy { 21. } else { 17. },
        theme::GOLD,
    );
    y + 54. + quote_h
}

fn building_list(buildings: &[&BuildingData], selected: &BuildingData) -> Option<UiAction> {
    for (i, b) in buildings.iter().enumerate() {
        let y = 142. + i as f32 * 48.;
        let active = b.id == selected.id;
        draw_rectangle(
            24.,
            y,
            324.,
            44.,
            if active {
                theme::PRIMARY
            } else {
                Color {
                    a: 0.78,
                    ..theme::PANEL_0
                }
            },
        );
        draw_body_text_in_box(&b.name, 38., y + 8., 300., 36., 17., theme::TEXT_STRONG);
        if macroquad_toolkit::input::was_clicked(24., y, 324., 44.) {
            return Some(UiAction::SelectTownBuilding(b.id.clone()));
        }
    }
    None
}
