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
        view_models::{building_decision_summary, format_resource_cost, projects_status_line},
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
    let w = (screen_width() - 410.).min(1160.);
    let art = w * 0.32;
    let x = 380. + art + 20.;
    let tw = w - art - 20.;
    draw_rectangle(
        364.,
        86.,
        w + 32.,
        414.,
        Color {
            a: 0.82,
            ..theme::PANEL_0
        },
    );
    draw_building_thumbnail(b, 380., 100., art, 236.);
    if secondary_button(
        380.,
        350.,
        art,
        44.,
        if state.inspecting {
            &data.ui_text.common.close_inspection
        } else {
            &data.ui_text.common.inspect_button
        },
    ) || macroquad_toolkit::input::was_clicked(380., 100., art, 236.)
    {
        return Some(UiAction::ToggleInspection);
    }
    draw_body_text_in_box(
        &format!("{}   {}/{}", b.name, summary.build_count, b.build_limit),
        x,
        104.,
        tw,
        64.,
        23.,
        theme::TEXT_STRONG,
    );
    let needs = if summary.missing_prerequisite_names.is_empty() {
        summary.status_label.clone()
    } else {
        format!(
            "{} {}",
            t.requires_label,
            summary.missing_prerequisite_names.join(", ")
        )
    };
    draw_body_text_in_box(&needs, x, 170., tw, 68., 17., summary.status_color);
    let effects = summary
        .effect_lines
        .iter()
        .chain(&summary.unlock_labels)
        .filter(|s| **s != data.ui_text.common.none_label)
        .cloned()
        .collect::<Vec<_>>()
        .join("   ·   ");
    draw_body_text_in_box(
        if state.inspecting {
            &b.description
        } else {
            &effects
        },
        x,
        240.,
        tw,
        160.,
        17.,
        theme::TEXT_BODY,
    );
    if summary.status_label != t.built_out_label {
        draw_body_text_in_box(
            &format_resource_cost(&data.ui_text, &b.cost),
            380.,
            416.,
            w - 214.,
            74.,
            19.,
            if summary.can_afford {
                theme::GOLD
            } else {
                theme::WARNING
            },
        );
        if summary.can_afford
            && summary.missing_prerequisite_names.is_empty()
            && !state.inspecting
            && primary_button(380. + w - 192., 420., 192., 52., &t.build_selected_button)
        {
            return Some(UiAction::PurchaseBuilding(b.id.clone()));
        }
    }
    if state.selected_group_id == "projects" {
        draw_rectangle(
            364.,
            500.,
            w + 32.,
            84.,
            Color {
                a: 0.82,
                ..theme::PANEL_0
            },
        );
        draw_body_text_in_box(
            &projects_status_line(data, game),
            380.,
            506.,
            w,
            76.,
            16.,
            theme::TEXT_BODY,
        );
    }
    None
}
