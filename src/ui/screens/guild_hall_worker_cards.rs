//! Worker cards and assignment controls for the guild hall.

use crate::data::GameData;
use crate::engine::preview_guild_job;
use crate::state::{CompanionJobState, GameState};
use crate::ui::actions::UiAction;
use crate::ui::chrome::{draw_tier_panel, PanelTier};
use crate::ui::components::{draw_character_card, draw_empty_state, CharacterCardSpec};
use crate::ui::core::{primary_button, secondary_button, utility_button};
use crate::ui::layout;
use crate::ui::screens::roster_window::{
    draw_roster_pager, roster_panel_height, RosterWindow, ROSTER_COLUMNS,
};
use crate::ui::theme;
use crate::ui::view_models::{assignment_label, species_name_by_id, worker_decision_summary};

/// The two worker columns have distinct coordinates and state, so the explicit
/// arguments keep each card renderer independent and easy to audit.
const WORKER_CARD_H: f32 = 104.0;
const WORKER_HEADER_H: f32 = 52.0;

// The card renderer receives both column geometry and its independent display
// state so the assigned and available lists cannot share accidental offsets.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_worker_cards(
    data: &GameData,
    game_state: &GameState,
    selected_room: &crate::data::GuildRoomData,
    workers: &[&crate::state::CompanionState],
    x: f32,
    y: f32,
    w: f32,
    title: &str,
    collapse_empty: bool,
    roster_page: usize,
    footer_y: f32,
) -> Option<UiAction> {
    // The panel used to clamp to 330px while the loop below drew a card for
    // every worker regardless — so a full guild's Available column ran nine rows
    // past its own frame, through the footer and off the bottom of the screen,
    // and the companions on those rows could not be clicked at all. The column
    // now sizes itself from the space it really has and pages the rest.
    let window = RosterWindow::from_panel(
        workers.len(),
        roster_page,
        footer_y - y - WORKER_HEADER_H - layout::SECTION_GAP,
        WORKER_CARD_H,
        ROSTER_COLUMNS,
    );
    let panel_h = if workers.is_empty() {
        if collapse_empty {
            118.0
        } else {
            136.0
        }
    } else {
        roster_panel_height(&window, WORKER_HEADER_H, WORKER_CARD_H)
    };
    draw_tier_panel(x, y, w, panel_h, Some(title), PanelTier::Support, false);
    if workers.is_empty() {
        draw_empty_state(
            x + 8.0,
            y + 40.0,
            w - 16.0,
            if collapse_empty { 62.0 } else { 120.0 },
            &data.ui_text.guild_hall_management.empty_bucket_title,
            &data.ui_text.guild_hall_management.empty_bucket_detail,
        );
        return None;
    }

    let card_w = (w - layout::PANEL_PADDING * 2.0 - layout::SECTION_GAP) / 2.0;
    for (index, monster) in workers
        .iter()
        .skip(window.first_index)
        .take(window.visible_count)
        .enumerate()
    {
        let col = index % ROSTER_COLUMNS;
        let row = index / ROSTER_COLUMNS;
        let card_x = x + layout::PANEL_PADDING + col as f32 * (card_w + layout::SECTION_GAP);
        let card_y = y + 42.0 + row as f32 * 104.0;
        let preview = preview_guild_job(data, game_state, monster, &selected_room.id).ok();
        let prediction = preview
            .as_ref()
            .map(|value| {
                // Only call out condition when it is actually costing the guild
                // something, so a healthy roster's card stays quiet.
                let condition_note = if value.effectiveness_pct < 100 {
                    format!(" | Worn {}%", value.effectiveness_pct)
                } else {
                    String::new()
                };
                // Ordered by what the player is deciding with, because the box
                // holds about thirty characters and `draw_body_text_in_box`
                // drops whole words past that without a mark. Score used to sit
                // last: at a late-campaign purse the line ran one token over
                // and every card in the capture read "... | Prep 1 | Score"
                // with the number gone — which reads as a missing value, not as
                // truncation, on the number the whole screen exists to compare.
                //
                // What can still fall off the end is the residue and materials
                // tail, and that is deliberate: those are room-wide figures the
                // panel above already reports in full, while score, gold, prep
                // and the condition warning are per-companion.
                format!(
                    "Score {} | {}g | Prep {}{} | {}r {}m",
                    value.success_score,
                    value.projected_gold,
                    value.preparation_quality,
                    condition_note,
                    value.projected_arcane_residue,
                    value.projected_materials,
                )
            })
            .unwrap_or_else(|| {
                data.ui_text
                    .guild_hall_management
                    .no_preview_message
                    .clone()
            });
        let summary = worker_decision_summary(data, monster, prediction);

        let species_label = species_name_by_id(data, &monster.species_id);
        // A companion already committed to a contract cannot take a shift: the
        // day cycle resolves the booking first and discards whatever else she
        // was rostered for. The card says so rather than offering a button that
        // errors, and greys out so the eye skips her.
        let is_booked = crate::engine::is_booked_for_contract(game_state, &monster.id);
        let card = draw_character_card(
            data,
            monster,
            card_x,
            card_y,
            card_w,
            92.0,
            CharacterCardSpec {
                name: &monster.name,
                species: &species_label,
                state: if is_booked {
                    &data.ui_text.common.assignment_booked_label
                } else {
                    assignment_label(data, &monster.current_job)
                },
                key_value: &summary.prediction_line,
                color: summary.highlight,
                state_color: if is_booked {
                    theme::WARNING
                } else {
                    summary.highlight
                },
                selected: false,
                disabled: is_booked,
            },
        );

        let assigned_to_selected = matches!(&monster.current_job, CompanionJobState::GuildJob { room_id } if room_id == &selected_room.id);
        if !assigned_to_selected
            && !is_booked
            && primary_button(
                card.action_x,
                card.action_y,
                card.action_w,
                22.0,
                &data.ui_text.guild_hall_management.assign_button,
            )
        {
            return Some(UiAction::AssignMonsterToRoom(
                monster.id.clone(),
                selected_room.id.clone(),
            ));
        }
        let mut support_y = if assigned_to_selected {
            card.action_y
        } else {
            card.action_y + 24.0
        };
        // Rest is as futile as a shift for a booked companion: day resolution
        // settles the contract and skips her, so the rest never runs and her
        // fatigue never comes down. Offering the button would be the same lie in
        // a quieter place.
        if !matches!(monster.current_job, CompanionJobState::Resting)
            && !is_booked
            && secondary_button(
                card.action_x,
                support_y,
                card.action_w,
                22.0,
                &data.ui_text.guild_hall_management.rest_button,
            )
        {
            return Some(UiAction::AssignMonsterToRest(monster.id.clone()));
        }
        if matches!(monster.current_job, CompanionJobState::Resting) {
            support_y = if assigned_to_selected {
                card.action_y
            } else {
                card.action_y + 24.0
            };
        } else {
            support_y += 24.0;
        }
        if !matches!(monster.current_job, CompanionJobState::Idle)
            && utility_button(
                card.action_x,
                support_y,
                card.action_w,
                22.0,
                &data.ui_text.guild_hall_management.idle_button,
            )
        {
            return Some(UiAction::AssignMonsterToIdle(monster.id.clone()));
        }
    }

    draw_roster_pager(
        &window,
        workers.len(),
        x + layout::PANEL_PADDING,
        y + WORKER_HEADER_H - 10.0 + window.card_rows() as f32 * WORKER_CARD_H,
        w - layout::PANEL_PADDING * 2.0,
        UiAction::ShowRosterPage,
    )
}

