//! One room at a time, with its training and projected yield.
use crate::{
    data::GameData,
    engine::preview_guild_job,
    state::{CompanionJobState, GameState, GuildHallManagementState},
    ui::{
        actions::UiAction,
        art::draw_room_thumbnail,
        core::{draw_body_text_in_box, secondary_button},
        theme,
        view_models::{
            fill_template, history_gain_chance_label_from_progress, trained_skill_codes_label,
        },
    },
};
use macroquad::prelude::*;
pub(super) fn selected_room<'a>(
    data: &'a GameData,
    guild_jobs_state: &GuildHallManagementState,
    game_state: &'a GameState,
) -> (
    Vec<&'a crate::data::GuildRoomData>,
    Option<&'a crate::data::GuildRoomData>,
) {
    let available_rooms = data
        .guild_rooms
        .rooms
        .iter()
        .filter(|room| game_state.town.unlocked_room_ids.contains(&room.id))
        .collect::<Vec<_>>();

    let selected_room = available_rooms
        .iter()
        .find(|room| room.id == guild_jobs_state.selected_room_id)
        .copied()
        .or_else(|| available_rooms.first().copied());

    (available_rooms, selected_room)
}

pub(super) fn room(
    data: &GameData,
    game: &GameState,
    rooms: &[&crate::data::GuildRoomData],
    room: &crate::data::GuildRoomData,
) -> Option<UiAction> {
    let t = &data.ui_text.guild_hall_management;
    let y = 114.;
    let x = screen_width() * 0.26;
    draw_room_thumbnail(room, 24., y, x - 48., 144.);
    draw_body_text_in_box(
        &room.name,
        x,
        y,
        screen_width() - x - 220.,
        44.,
        24.,
        theme::TEXT_STRONG,
    );
    let training = trained_skill_codes_label(data, &room.trained_skill_ids);
    let history = history_gain_chance_label_from_progress(data, room);
    draw_body_text_in_box(
        &format!(
            "{} {}   ·   {} {}   ·   {} {}",
            t.tier_label, room.service_tier, t.trains_label, training, t.history_label, history
        ),
        x,
        y + 48.,
        screen_width() - x - 36.,
        46.,
        16.,
        theme::TEXT_BODY,
    );
    let mut totals = [0; 4];
    let mut staffed = false;
    for m in &game.monsters {
        if matches!(&m.current_job, CompanionJobState::GuildJob{room_id} if room_id==&room.id) {
            staffed = true;
            if let Ok(p) = preview_guild_job(data, game, m, &room.id) {
                totals[0] += p.projected_gold;
                totals[1] += p.projected_arcane_residue;
                totals[2] += p.projected_materials;
                totals[3] += p.preparation_quality;
            }
        }
    }
    let output = if staffed {
        format!(
            "{}   ·   {} {}   ·   {} {}",
            fill_template(
                &t.projected_output_template,
                &[
                    ("{gold}", totals[0].to_string()),
                    ("{residue}", totals[1].to_string())
                ]
            ),
            t.materials_label,
            totals[2],
            t.preparation_quality_label,
            totals[3]
        )
    } else {
        t.no_workers_assigned_message.clone()
    };
    draw_body_text_in_box(
        &output,
        x,
        y + 96.,
        screen_width() - x - 32.,
        50.,
        17.,
        theme::GOLD,
    );
    if rooms.len() > 1 {
        let i = rooms.iter().position(|r| r.id == room.id)?;
        for (offset, label, next) in [
            (188., "<", (i + rooms.len() - 1) % rooms.len()),
            (100., ">", (i + 1) % rooms.len()),
        ] {
            if secondary_button(screen_width() - offset, y, 76., 44., label) {
                return Some(UiAction::SelectGuildRoom(rooms[next].id.clone()));
            }
        }
    }
    None
}
