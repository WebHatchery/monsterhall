//! Roster paging and assignment controls for the expedition planning screen.

use crate::data::{GameData, TowerFloorData};
use crate::state::{CompanionJobState, ExpeditionPlanningState, GameState};
use crate::ui::actions::UiAction;
use crate::ui::chrome::{draw_tier_panel, PanelTier};
use crate::ui::components::{draw_character_card, draw_empty_state, CharacterCardSpec};
use crate::ui::core::{primary_button, secondary_button, utility_button};
use crate::ui::layout;
use crate::ui::screens::expedition_planning_layout::ExpeditionLayout;
use crate::ui::screens::expedition_roster::expedition_species_label;
use crate::ui::screens::roster_window::{
    draw_roster_pager, roster_panel_height, RosterWindow, ROSTER_COLUMNS,
};
use crate::ui::theme;
use crate::ui::view_models::{assignment_label, fill_template, monster_depth_role_label};

pub(super) fn draw_expedition_team(
    data: &GameData,
    expedition_state: &ExpeditionPlanningState,
    game_state: &GameState,
    layout: &ExpeditionLayout,
    selected_floor: &TowerFloorData,
) -> Option<UiAction> {
    let expedition_text = &data.ui_text.expedition_planning;
    let roster = RosterWindow::from_panel(
        game_state.monsters.len(),
        expedition_state.roster_page,
        layout.team_h - 58.0,
        104.0,
        ROSTER_COLUMNS,
    );
    let visible_team_h = if game_state.monsters.is_empty() {
        150.0
    } else {
        roster_panel_height(&roster, 58.0, 104.0).min(layout.team_h)
    };
    draw_tier_panel(
        layout.left_margin,
        layout.team_y,
        layout.content_width,
        visible_team_h,
        Some(&expedition_text.team_panel_title),
        PanelTier::Support,
        false,
    );

    if game_state.monsters.is_empty() {
        draw_empty_state(
            layout.left_margin + 8.0,
            layout.team_y + 40.0,
            layout.content_width - 16.0,
            (visible_team_h - 56.0).max(92.0),
            &expedition_text.team_empty_title,
            &expedition_text.team_empty_message,
        );
    } else {
        let card_w =
            (layout.content_width - layout::PANEL_PADDING * 2.0 - layout::SECTION_GAP) / 2.0;
        for (index, monster) in game_state
            .monsters
            .iter()
            .skip(roster.first_index)
            .take(roster.visible_count)
            .enumerate()
        {
            let col = index % ROSTER_COLUMNS;
            let row = index / ROSTER_COLUMNS;
            let x = layout.left_margin
                + layout::PANEL_PADDING
                + col as f32 * (card_w + layout::SECTION_GAP);
            let y = layout.team_y + 46.0 + row as f32 * 104.0;
            let assigned = matches!(monster.current_job, CompanionJobState::OnExpedition { .. });
            // Booked companions cannot join a run — day resolution settles the
            // contract first — so the party preview must not invite the player
            // to count her stats into it.
            let is_booked = crate::engine::is_booked_for_contract(game_state, &monster.id);
            let state_label = if is_booked {
                &data.ui_text.common.assignment_booked_label
            } else {
                assignment_label(data, &monster.current_job)
            };
            let species_label = expedition_species_label(data, selected_floor, monster);
            // This card carried one figure — her instability — on the screen
            // whose entire job is choosing who goes down the tower, and
            // instability is the one number a run does not turn on. Twenty
            // companions read as twenty identical cards.
            //
            // What a run actually turns on: her role against the mission's
            // preferred one, power for materials, endurance for coming back
            // unhurt, instinct for residue, and how worn she already is. Her
            // rank moved up beside the species, because a floor's
            // `required_roster` is written in stars.
            let stats = crate::engine::effective_stats(data, monster);
            let effectiveness = crate::engine::companion_effectiveness(data, monster);
            let condition_note = if effectiveness < 100 {
                fill_template(
                    &expedition_text.worn_effectiveness_template,
                    &[("{effectiveness}", effectiveness.to_string())],
                )
            } else {
                String::new()
            };
            let key_value = fill_template(
                &expedition_text.party_stats_template,
                &[
                    ("{role}", monster_depth_role_label(data, monster).to_owned()),
                    ("{power}", stats.power.to_string()),
                    ("{endurance}", stats.endurance.to_string()),
                    ("{instinct}", stats.instinct.to_string()),
                    ("{condition}", condition_note),
                    ("{instability}", monster.corruption.to_string()),
                ],
            );
            let card = draw_character_card(
                data,
                monster,
                x,
                y,
                card_w,
                92.0,
                CharacterCardSpec {
                    name: &monster.name,
                    species: &species_label,
                    state: state_label,
                    key_value: &key_value,
                    color: if assigned {
                        theme::POSITIVE
                    } else {
                        theme::PRIMARY
                    },
                    state_color: if assigned {
                        theme::POSITIVE
                    } else {
                        theme::WARNING
                    },
                    selected: assigned,
                    disabled: false,
                },
            );
            let mut action_y = card.action_y;
            if !assigned
                && !is_booked
                && primary_button(
                    card.action_x,
                    action_y,
                    card.action_w,
                    22.0,
                    &data.ui_text.common.assign_button,
                )
            {
                return Some(UiAction::AssignMonsterToExpedition(
                    monster.id.clone(),
                    selected_floor.id.clone(),
                ));
            }
            if !assigned {
                action_y += 24.0;
            }
            // Same reason as the Assign button above: a booked companion is
            // skipped by day resolution, so resting her recovers nothing.
            if !matches!(monster.current_job, CompanionJobState::Resting)
                && !is_booked
                && secondary_button(
                    card.action_x,
                    action_y,
                    card.action_w,
                    22.0,
                    &data.ui_text.common.rest_button,
                )
            {
                return Some(UiAction::AssignMonsterToRest(monster.id.clone()));
            }
            if !matches!(monster.current_job, CompanionJobState::Resting) {
                action_y += 24.0;
            }
            if !matches!(monster.current_job, CompanionJobState::Idle)
                && utility_button(
                    card.action_x,
                    action_y,
                    card.action_w,
                    22.0,
                    &data.ui_text.common.idle_button,
                )
            {
                return Some(UiAction::AssignMonsterToIdle(monster.id.clone()));
            }
        }

        if let Some(action) = draw_roster_pager(
            &roster,
            game_state.monsters.len(),
            layout.left_margin + layout::PANEL_PADDING,
            layout.team_y + 46.0 + roster.card_rows() as f32 * 104.0,
            layout.content_width - layout::PANEL_PADDING * 2.0,
            UiAction::ShowRosterPage,
        ) {
            return Some(action);
        }
    }

    None
}

