//! Stable worker rows. Keep every assignee reachable on the same pager.
use super::roster_window::{draw_roster_pager, RosterWindow};
use crate::{
    data::{GameData, GuildRoomData},
    engine::{companion_skill_value, is_booked_for_contract, preview_guild_job},
    state::{CompanionJobState, GameState},
    ui::{
        actions::UiAction,
        art::draw_species_portrait,
        core::{draw_body_text_in_box, primary_button, secondary_button},
        theme,
        view_models::{assignment_label, skill_code},
    },
};
use macroquad::prelude::*;

pub(super) fn draw_worker_cards(
    data: &GameData,
    game: &GameState,
    room: &GuildRoomData,
    page: usize,
    footer: f32,
) -> Option<UiAction> {
    let t = &data.ui_text.guild_hall_management;
    let y = 274.;
    let w = (screen_width() - 48.).min(1520.);
    if game.monsters.is_empty() {
        draw_body_text_in_box(
            &t.empty_bucket_detail,
            24.,
            y,
            w,
            50.,
            18.,
            theme::TEXT_BODY,
        );
        return None;
    }
    let window = RosterWindow::from_panel(game.monsters.len(), page, footer - y - 46., 140., 1);
    for (i, m) in game
        .monsters
        .iter()
        .skip(window.first_index)
        .take(window.visible_count)
        .enumerate()
    {
        let top = y + i as f32 * 140.;
        draw_rectangle(
            24.,
            top,
            w,
            130.,
            Color {
                a: 0.8,
                ..theme::PANEL_0
            },
        );
        draw_species_portrait(data, m, 24., top, 90., 130.);
        let assigned =
            matches!(&m.current_job, CompanionJobState::GuildJob{room_id} if room_id==&room.id);
        let booked = is_booked_for_contract(game, &m.id);
        let job = if booked {
            &data.ui_text.common.assignment_booked_label
        } else if assigned {
            &t.assigned_here_panel_title
        } else {
            assignment_label(data, &m.current_job)
        };
        draw_body_text_in_box(
            &m.name,
            130.,
            top + 8.,
            w * 0.29,
            68.,
            19.,
            theme::TEXT_STRONG,
        );
        draw_body_text_in_box(
            job,
            130.,
            top + 80.,
            w * 0.29,
            46.,
            16.,
            if booked { theme::WARNING } else { theme::INFO },
        );
        let ax = w - 222.;
        prediction(data, game, m, room, top, w);
        if macroquad_toolkit::input::was_clicked(24., top, 90., 130.) {
            return Some(UiAction::OpenMonsterProfile(m.id.clone()));
        }
        if !assigned && !booked && primary_button(ax, top + 14., 230., 44., &t.assign_button) {
            return Some(UiAction::AssignMonsterToRoom(m.id.clone(), room.id.clone()));
        }
        if !booked
            && !matches!(m.current_job, CompanionJobState::Resting)
            && secondary_button(ax, top + 70., 110., 44., &t.rest_button)
        {
            return Some(UiAction::AssignMonsterToRest(m.id.clone()));
        }
        if !matches!(m.current_job, CompanionJobState::Idle)
            && secondary_button(ax + 120., top + 70., 110., 44., &t.idle_button)
        {
            return Some(UiAction::AssignMonsterToIdle(m.id.clone()));
        }
    }
    draw_roster_pager(
        &window,
        game.monsters.len(),
        24.,
        y + window.visible_count as f32 * 140.,
        w,
        UiAction::ShowRosterPage,
    )
}

fn prediction(
    data: &GameData,
    game: &GameState,
    m: &crate::state::CompanionState,
    room: &GuildRoomData,
    top: f32,
    w: f32,
) {
    let t = &data.ui_text.guild_hall_management;
    let skills = room
        .trained_skill_ids
        .iter()
        .map(|id| {
            format!(
                "{} {}",
                skill_code(data, id),
                companion_skill_value(&m.skills, id)
            )
        })
        .collect::<Vec<_>>()
        .join("  ");
    let x = 148. + w * 0.29;
    let ax = w - 222.;
    let condition = format!(
        "{}   ·   {} {}   {} {}   {} {}",
        skills,
        data.ui_text.monster_profile.fatigue_label,
        m.fatigue,
        data.ui_text.monster_profile.stress_label,
        m.stress,
        data.ui_text.monster_profile.injury_label,
        m.injury
    );
    draw_body_text_in_box(
        &condition,
        x,
        top + 10.,
        ax - x - 16.,
        54.,
        16.,
        if m.injury > 0 {
            theme::WARNING
        } else {
            theme::TEXT_BODY
        },
    );
    let result = preview_guild_job(data, game, m, &room.id)
        .map(|p| {
            format!(
                "{}g   ·   {} {}   ·   {}r   {}m   ·   {}%",
                p.projected_gold,
                t.preparation_quality_label,
                p.preparation_quality,
                p.projected_arcane_residue,
                p.projected_materials,
                p.effectiveness_pct
            )
        })
        .unwrap_or_else(|_| t.no_preview_message.clone());
    draw_body_text_in_box(&result, x, top + 68., ax - x - 16., 56., 16., theme::GOLD);
}
