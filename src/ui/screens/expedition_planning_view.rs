//! Destination, route and departure share one live forecast.
use super::{
    expedition_planning_layout::*,
    expedition_planning_sections::destinations,
    expedition_planning_team::{companion, party, roster},
};
use crate::{
    data::{GameData, MissionData, TowerFloorData},
    engine::{preview_expedition_plan, ExpeditionPlanPreview},
    state::{ExpeditionPlanningState, ExpeditionPriority, ExpeditionView as View, GameState},
    ui::{
        actions::UiAction,
        art::{draw_floor_preview, draw_ui_icon, UiIcon},
        art_assets::draw_floor_thumbnail_art,
        chrome::{draw_standard_gameplay_footer, draw_top_utility_bar},
        core::draw_heading,
        view_models::fill_template,
    },
};
use macroquad::prelude::*;
use macroquad_toolkit::input::was_clicked_rect;

pub(super) struct Plan<'a> {
    pub data: &'a GameData,
    pub state: &'a ExpeditionPlanningState,
    pub game: &'a GameState,
    pub floor: &'a TowerFloorData,
    pub mission: &'a MissionData,
    pub forecast: Result<ExpeditionPlanPreview, String>,
}

pub fn draw_expedition_planning(
    data: &GameData,
    state: &ExpeditionPlanningState,
    game: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let l = Layout::new();
    let r = l.area;
    let t = &data.ui_text.expedition_planning;
    clear_background(color_u8!(18, 16, 25, 255));
    line(
        Rect::new(r.x, 14., r.w - 142., 54.),
        &t.title,
        if r.w < 500. { 17. } else { 26. },
        INK,
    );
    let mut action = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu);
    let footer = screen_height() - 84.;
    panel(Rect::new(r.x, footer, r.w, 72.), PAPER);
    action = action.or(draw_standard_gameplay_footer(
        data,
        r.x,
        footer,
        r.w,
        Some(UiAction::OpenExpeditionPlanning),
    ));
    if let Some(msg) = last_error {
        line(
            Rect::new(r.x + r.w * 0.36, 6., r.w * 0.64 - 150., 62.),
            msg,
            16.,
            ALERT,
        );
    }
    let Some(floor) = data
        .floors
        .floors
        .iter()
        .find(|f| f.id == state.selected_floor_id)
    else {
        line(r, &t.no_floor_message, 18., LIGHT);
        return action;
    };
    let mission = data
        .missions
        .missions
        .iter()
        .find(|m| m.id == state.selected_mission_id)?;
    let forecast = preview_expedition_plan(data, game, &floor.id, &mission.id, &state.priority);
    let p = Plan {
        data,
        state,
        game,
        floor,
        mission,
        forecast,
    };
    let intent = match &state.view {
        View::Roster => roster(&p, &l),
        View::Companion(id) => companion(&p, &l, id),
        View::Details => details(&p, r),
        View::Mission | View::Approach => options(&p, r),
        _ if l.narrow => {
            let width = r.w / 3.;
            for (i, (label, view)) in [
                (&t.destinations, View::Destinations),
                (&t.route_tab, View::Route),
                (&t.party_tab, View::Party),
            ]
            .into_iter()
            .enumerate()
            {
                if choice(
                    Rect::new(r.x + i as f32 * width, 64., width - 3., 46.),
                    label,
                    state.view == view,
                ) {
                    action = Some(UiAction::ExpeditionView(view));
                }
            }
            match state.view {
                View::Destinations => destinations(data, state, game, &l),
                View::Party => party(&p, &l),
                _ => route(&p, l.center),
            }
        }
        _ => destinations(data, state, game, &l)
            .or(route(&p, l.center))
            .or(party(&p, &l)),
    };
    if state.destinations.absorbs_press()
        || state.roster.absorbs_press()
        || state.party.absorbs_press()
    {
        None
    } else {
        action.or(intent)
    }
}

fn approaches(data: &GameData) -> [(&str, ExpeditionPriority); 5] {
    let t = &data.ui_text.expedition_planning;
    [
        (&t.balanced_button, ExpeditionPriority::Balanced),
        (&t.aggressive_button, ExpeditionPriority::Aggressive),
        (&t.safe_button, ExpeditionPriority::Safe),
        (&t.recovery_button, ExpeditionPriority::RecoveryFocused),
        (&t.curiosity_button, ExpeditionPriority::Curiosity),
    ]
}

fn route(p: &Plan, r: Rect) -> Option<UiAction> {
    panel(r, PAPER);
    let t = &p.data.ui_text.expedition_planning;
    let x = r.x + 16.;
    let w = r.w - 32.;
    let h = (r.h * 0.51).min(r.h - 332.).max(60.);
    if !draw_floor_thumbnail_art(&p.floor.id, r.x, r.y, r.w, h) {
        draw_floor_preview(p.floor, r.x, r.y, r.w, h);
    }
    let y = r.y + h;
    let depth = fill_template(
        &t.floor_depth_template,
        &[("{depth}", p.floor.depth.to_string())],
    );
    line(Rect::new(x, y + 6., w - 94., 42.), &p.floor.name, 21., INK);
    line(Rect::new(x + w - 84., y + 10., 92., 32.), &depth, 16., SOFT);
    draw_ui_icon(UiIcon::NavJournal, r.right() - 50., r.y + 10., 38., WHITE);
    if was_clicked_rect(Rect { h: h + 48., ..r }) {
        return Some(UiAction::ExpeditionView(View::Details));
    }
    let (approach, _) = approaches(p.data)
        .into_iter()
        .find(|(_, a)| std::mem::discriminant(a) == std::mem::discriminant(&p.state.priority))?;
    let split = w * 0.55;
    for (left, width, heading, label, view) in [
        (
            x,
            split - 8.,
            &t.mission_title,
            p.mission.name.as_str(),
            View::Mission,
        ),
        (
            x + split,
            w - split,
            &t.approach_title,
            approach,
            View::Approach,
        ),
    ] {
        line(Rect::new(left, y + 54., width, 30.), heading, 15., SOFT);
        let b = Rect::new(left, y + 84., width, 48.);
        if choice(b, label, false) {
            return Some(UiAction::ExpeditionView(view));
        }
        let v = vec2(b.right() - 14., b.y + 25.);
        draw_triangle(
            v + vec2(-5., -3.),
            v + vec2(5., -3.),
            v + vec2(0., 4.),
            SOFT,
        );
    }
    match &p.forecast {
        Ok(preview) => {
            let bottom = r.bottom() - 78.;
            hazards(p, preview, Rect::new(x, y + 146., w, bottom - y - 146.));
            line(Rect::new(x, bottom, w, 30.), &t.expected_rewards, 16., SOFT);
            resources(
                Rect::new(x, bottom + 32., w, 36.),
                &[
                    (
                        UiIcon::ResourceMaterials,
                        preview.projected_materials,
                        false,
                    ),
                    (
                        UiIcon::ResourceResidue,
                        preview.projected_arcane_residue,
                        false,
                    ),
                    (UiIcon::ResourceEgg, preview.projected_eggs, false),
                    (UiIcon::ResourceRelic, preview.projected_relics, false),
                ],
            );
        }
        Err(msg) => line(Rect::new(x, y + 150., w, 160.), msg, 16., ALERT),
    }
    None
}

pub(super) fn resources(r: Rect, items: &[(UiIcon, u32, bool)]) {
    let count = items.iter().filter(|(_, v, _)| *v > 0).count().max(1);
    let extra = if items.iter().any(|(_, v, _)| *v >= 1000) {
        28.
    } else {
        0.
    };
    let step = ((r.w - extra) / count as f32).min(146.);
    for (i, &(icon, value, short)) in items.iter().filter(|(_, v, _)| *v > 0).enumerate() {
        let x = r.x + i as f32 * step + if i == 0 { 0. } else { extra };
        draw_ui_icon(icon, x, r.y, 32., WHITE);
        let amount = if value >= 1000 {
            format!("{},{:03}", value / 1000, value % 1000)
        } else {
            value.to_string()
        };
        line(
            Rect::new(
                x + 34.,
                r.y + 2.,
                step - 32. + if i == 0 { extra } else { 0. },
                34.,
            ),
            &amount,
            17.,
            if short { ALERT } else { LIGHT },
        );
    }
}

fn hazards(p: &Plan, preview: &ExpeditionPlanPreview, r: Rect) {
    let t = &p.data.ui_text.expedition_planning;
    let open = preview
        .hazard_countermeasures
        .iter()
        .filter(|h| !h.matched)
        .collect::<Vec<_>>();
    let heading = if preview.hazard_countermeasures.is_empty() {
        &t.no_hazards
    } else if open.is_empty() {
        &t.all_clear
    } else {
        &t.hazards_title
    };
    line(
        Rect { h: 32., ..r },
        heading,
        17.,
        if open.is_empty() { GOOD } else { INK },
    );
    if preview.hazard_countermeasures.is_empty() {
        line(
            Rect::new(r.x, r.y + 34., r.w, r.h - 36.),
            &p.mission.description,
            15.,
            SOFT,
        );
    }
    let cols = if open.len() > 2 { 2 } else { 1 };
    for (i, h) in open.iter().enumerate() {
        let x = r.x + (i % cols) as f32 * r.w / cols as f32;
        let y = r.y + 32. + (i / cols) as f32 * ((r.h - 32.) / 2.).clamp(30., 50.);
        let counter = p
            .floor
            .hazard_countermeasures
            .iter()
            .find(|c| c.label == h.label);
        let icon = match counter.map(|c| c.hazard_tag.as_str()) {
            Some("memory_tide" | "void_tides" | "false_horizons") => UiIcon::StatInstinct,
            Some("flooded_shelves" | "root_memory" | "harmonic_fault") => UiIcon::StatEndurance,
            Some("dream_spores" | "living_wards") => UiIcon::ConditionCorruption,
            _ => UiIcon::StatusWarning,
        };
        if cols == 1 && r.w > 394. {
            if let Some(id) = counter.and_then(|c| c.species_ids.first()) {
                let species = crate::ui::view_models::species_name_by_id(p.data, id);
                line(
                    Rect::new(x + r.w * 0.56, y + 1., r.w * 0.44, 32.),
                    &species,
                    15.,
                    SOFT,
                );
            }
        }
        draw_ui_icon(icon, x, y, 28., WHITE);
        line(
            Rect::new(x + 34., y + 1., r.w / cols as f32 - 36., 32.),
            &h.label,
            16.,
            LIGHT,
        );
    }
}

fn options(p: &Plan, r: Rect) -> Option<UiAction> {
    let t = &p.data.ui_text.expedition_planning;
    let mission = p.state.view == View::Mission;
    let width = r.w.min(750.);
    let x = r.x + (r.w - width) * 0.5;
    panel(Rect { x, w: width, ..r }, PAPER);
    draw_heading(
        if mission {
            &t.mission_title
        } else {
            &t.approach_title
        },
        x + 16.,
        r.y + 40.,
        20.,
    );
    if choice(
        Rect::new(x + width - 134., r.y + 8., 120., 46.),
        &p.data.ui_text.common.close_button,
        false,
    ) {
        return Some(UiAction::ExpeditionView(View::Route));
    }
    let step = ((r.h - 76.) / 6.).min(98.);
    let row = |i: usize| Rect::new(x + 16., r.y + 66. + i as f32 * step, width - 32., step - 8.);
    if mission {
        for (i, id) in p.floor.mission_ids.iter().enumerate() {
            let m = p.data.missions.missions.iter().find(|m| m.id == *id)?;
            if choice(row(i), &m.name, id == &p.mission.id) {
                return Some(UiAction::SelectExpeditionMission(id.clone()));
            }
        }
    } else {
        for (i, (name, a)) in approaches(p.data).into_iter().enumerate() {
            if choice(
                row(i),
                name,
                std::mem::discriminant(&a) == std::mem::discriminant(&p.state.priority),
            ) {
                return Some(UiAction::SetExpeditionPriority(a));
            }
        }
    }
    None
}

fn details(p: &Plan, r: Rect) -> Option<UiAction> {
    let t = &p.data.ui_text.expedition_planning;
    panel(r, PAPER);
    let width = (r.w * 0.43).min(780.);
    let side = r.w > 870.;
    if side {
        draw_floor_preview(p.floor, r.x + 12., r.y + 12., width, r.h - 24.);
    }
    let x = r.x + 18. + if side { width } else { 0. };
    let w = r.right() - x - 16.;
    let row = |dy, h| Rect::new(x, r.y + dy, w, h);
    line(row(12., 46.), &p.floor.name, 23., INK);
    line(
        row(60., 30.),
        &format!("{} {}", t.difficulty_label, p.floor.difficulty),
        17.,
        SOFT,
    );
    line(row(100., 112.), &p.floor.description, 16., INK);
    if let Ok(preview) = &p.forecast {
        let mut info = Vec::new();
        if preview
            .route_progress
            .as_ref()
            .is_some_and(|route| route.current_surveys == 0)
        {
            info.push(t.new_ground.clone());
        }
        info.extend(
            super::expedition_hazards::route_notes(t, preview)
                .into_iter()
                .flatten(),
        );
        if !info.is_empty() {
            line(row(214., 32.), &t.route_notes, 18., INK);
            line(row(250., 92.), &info.join("  ·  "), 16., SOFT);
        }
        line(row(344., 32.), &t.risk_notes, 18., INK);
        let mut risk = vec![risk_label(&p.data.ui_text, preview.injury_risk_score).to_string()];
        if let Some(note) = super::expedition_hazards::relic_note(t, preview) {
            risk.push(note);
        }
        if let Some(h) = super::expedition_hazards::hazard_counter_summary(t, preview) {
            risk.push(h);
        }
        line(row(380., r.h - 444.), &risk.join("  ·  "), 16., SOFT);
    }
    choice(
        Rect::new(x, r.bottom() - 58., w, 46.),
        &p.data.ui_text.common.close_inspection,
        false,
    )
    .then_some(UiAction::ExpeditionView(View::Route))
}
