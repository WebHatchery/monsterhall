//! Eligible-companion cards and paging for the contract desk.

use crate::data::GameData;
use crate::engine::ContractServiceOutcome;
use crate::state::GameState;
use crate::ui::actions::UiAction;
use crate::ui::chrome::{draw_tier_panel, PanelTier};
use crate::ui::components::{draw_character_card, draw_empty_state, CharacterCardSpec};
use crate::ui::core::{draw_body_text_in_box, primary_button};
use crate::ui::layout;
use crate::ui::screens::contract_candidate::blocked_candidate_summary;
use crate::ui::screens::roster_window::{draw_roster_pager, RosterWindow, ROSTER_COLUMNS};
use crate::ui::theme;
use crate::ui::view_models::{
    companion_skill_summary, evaluate_guest_candidate, fill_template, monster_quality_label,
    skill_code_legend, species_name_by_id, work_history_code_legend_lines, work_history_summary,
};

use super::contract_desk_sections::compact_text;
use super::contract_desk_sections::ContractDeskLayout;

pub(super) fn draw_eligible_panel(
    data: &GameData,
    game_state: &GameState,
    request: Option<&crate::state::ContractState>,
    layout: &ContractDeskLayout,
    roster_page: usize,
) -> Option<UiAction> {
    let panel_h = (layout.footer_y - layout.candidates_y - layout::SECTION_GAP).max(238.0);
    // Rows of cards the panel can hold, which is what decides whether the roster
    // needs paging. The panel keeps its full height either way — it is anchored
    // to the footer — so the pager sits under the cards rather than growing it.
    let roster = RosterWindow::from_panel(
        game_state.monsters.len(),
        roster_page,
        panel_h - CANDIDATE_PANEL_CHROME_H,
        100.0,
        ROSTER_COLUMNS,
    );
    draw_tier_panel(
        layout.left_margin,
        layout.candidates_y,
        layout.content_width,
        panel_h,
        Some(&data.ui_text.contract_desk.eligible_companions_panel_title),
        PanelTier::Support,
        false,
    );

    let Some(request) = request else {
        draw_empty_state(
            layout.left_margin + 8.0,
            layout.candidates_y + 40.0,
            layout.content_width - 16.0,
            120.0,
            &data.ui_text.contract_desk.no_selected_request_title,
            &data.ui_text.contract_desk.no_selected_request_message,
        );
        return None;
    };

    if game_state.monsters.is_empty() {
        draw_empty_state(
            layout.left_margin + 8.0,
            layout.candidates_y + 40.0,
            layout.content_width - 16.0,
            120.0,
            &data.ui_text.contract_desk.no_roster_title,
            &data.ui_text.contract_desk.no_selected_request_message,
        );
        return None;
    }

    draw_body_text_in_box(
        &skill_code_legend(data),
        layout.left_margin + layout::PANEL_PADDING,
        layout.candidates_y + 35.0,
        layout.content_width - layout::PANEL_PADDING * 2.0,
        18.0,
        12.0,
        theme::TEXT_MUTED,
    );
    for (index, line) in work_history_code_legend_lines(data).iter().enumerate() {
        draw_body_text_in_box(
            line,
            layout.left_margin + layout::PANEL_PADDING,
            layout.candidates_y + 52.0 + index as f32 * 17.0,
            layout.content_width - layout::PANEL_PADDING * 2.0,
            18.0,
            12.0,
            theme::TEXT_MUTED,
        );
    }

    let card_w = (layout.content_width - layout::PANEL_PADDING * 2.0 - layout::SECTION_GAP) / 2.0;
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
        let y = layout.candidates_y + CANDIDATE_CARD_START_Y + row as f32 * 100.0;
        let report = evaluate_guest_candidate(data, game_state, request, monster);
        // Three states, not two. A companion the booking refuses may still be
        // close enough to send for half, and drawing her as "Blocked" beside a
        // live Assign button meant the player found the halving out a day later
        // in the report. The engine's own answer, so the two cannot disagree.
        let outcome = crate::engine::contract_service_outcome(data, game_state, request, monster);
        let state_color = match outcome {
            ContractServiceOutcome::Full => theme::POSITIVE,
            ContractServiceOutcome::Partial => theme::WARNING,
            ContractServiceOutcome::Refused => theme::DANGER,
        };
        let gap_summary = || {
            let blocked_summary = blocked_candidate_summary(request, monster);
            if blocked_summary.is_empty() {
                compact_text(&report.failure_reasons.join(" | "), 54)
            } else {
                blocked_summary
            }
        };
        let detail = match outcome {
            ContractServiceOutcome::Full => fill_template(
                &data.ui_text.contract_desk.eligible_summary_template,
                &[
                    ("{skills}", companion_skill_summary(data, monster)),
                    ("{history}", work_history_summary(data, monster)),
                ],
            ),
            // Both short states show the same thing — what she is short of.
            // The badge above is what separates them, because a sentence
            // explaining half pay costs the whole line: at the card's width it
            // truncated to "Short of the terms, but close enough to send l..."
            // and the gaps, which are the actionable half, never appeared.
            ContractServiceOutcome::Partial | ContractServiceOutcome::Refused => gap_summary(),
        };
        let species_label = format!(
            "{} | {}",
            species_name_by_id(data, &monster.species_id),
            monster_quality_label(data, monster)
        );
        let is_assigned = request.assigned_monster_id.as_ref() == Some(&monster.id);
        let state_label = match outcome {
            ContractServiceOutcome::Full if is_assigned => {
                &data.ui_text.contract_desk.assigned_button
            }
            ContractServiceOutcome::Full => &data.ui_text.contract_desk.eligible_label,
            ContractServiceOutcome::Partial => &data.ui_text.contract_desk.half_pay_label,
            ContractServiceOutcome::Refused => &data.ui_text.contract_desk.blocked_label,
        };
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
                key_value: &detail,
                color: state_color,
                state_color,
                selected: is_assigned,
                disabled: false,
            },
        );

        if !is_assigned
            && outcome != ContractServiceOutcome::Refused
            && primary_button(
                card.action_x,
                card.action_y,
                card.action_w,
                24.0,
                &data.ui_text.common.assign_button,
            )
        {
            return Some(UiAction::AssignMonsterToGuest(
                request.request_id.clone(),
                monster.id.clone(),
            ));
        }
    }

    draw_roster_pager(
        &roster,
        game_state.monsters.len(),
        layout.left_margin + layout::PANEL_PADDING,
        layout.candidates_y + CANDIDATE_CARD_START_Y + roster.card_rows() as f32 * 100.0,
        layout.content_width - layout::PANEL_PADDING * 2.0,
        UiAction::ShowRosterPage,
    )
}

const CANDIDATE_CARD_START_Y: f32 = 92.0;
const CANDIDATE_PANEL_CHROME_H: f32 = CANDIDATE_CARD_START_Y + 8.0;
