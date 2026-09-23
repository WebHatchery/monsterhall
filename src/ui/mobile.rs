//! Compact touch-first screens for narrow browser and portrait viewports.

use macroquad::prelude::screen_width;

use crate::data::GameData;
use crate::state::{AppSettings, GamePhase, GameState};
use crate::ui::actions::UiAction;
use crate::ui::core::{
    draw_body_text, draw_body_text_in_box, primary_button, secondary_button, utility_button,
};
use crate::ui::theme;
use crate::ui::view_models::{action_from_action_hint, daily_priority_summary};

#[path = "mobile_intro.rs"]
mod mobile_intro;

pub(super) const MARGIN: f32 = 16.0;
pub(super) const BUTTON_H: f32 = 46.0;
pub(super) const BUTTON_GAP: f32 = 10.0;

pub(super) fn content_width() -> f32 {
    (screen_width() - MARGIN * 2.0).max(120.0)
}

pub(super) fn draw_header(title: &str, subtitle: &str) {
    draw_body_text_in_box(
        title,
        MARGIN,
        10.0,
        (content_width() - 140.0).max(120.0),
        38.0,
        24.0,
        theme::TEXT_STRONG,
    );
    draw_body_text_in_box(
        subtitle,
        MARGIN,
        52.0,
        content_width(),
        54.0,
        15.0,
        theme::TEXT_BODY,
    );
}

pub(super) fn draw_status(message: Option<&str>, y: f32) {
    if let Some(message) = message {
        draw_body_text_in_box(
            message,
            MARGIN,
            y,
            content_width(),
            42.0,
            15.0,
            theme::DANGER,
        );
    }
}

pub(super) fn button(y: f32, label: &str, primary: bool) -> bool {
    if primary {
        primary_button(MARGIN, y, content_width(), BUTTON_H, label)
    } else {
        secondary_button(MARGIN, y, content_width(), BUTTON_H, label)
    }
}

pub(super) fn paired_button(y: f32, left: &str, right: &str) -> (bool, bool) {
    let width = (content_width() - BUTTON_GAP) * 0.5;
    (
        primary_button(MARGIN, y, width, BUTTON_H, left),
        secondary_button(MARGIN + width + BUTTON_GAP, y, width, BUTTON_H, right),
    )
}

pub(super) fn draw_settings_button(data: &GameData) -> bool {
    utility_button(
        screen_width() - MARGIN - 124.0,
        12.0,
        124.0,
        34.0,
        &data.ui_text.common.settings_button,
    )
}

fn draw_mobile_town(
    data: &GameData,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.town_overview;
    draw_header(&ui.priority_panel_title, &ui.subtitle);
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    let priority = daily_priority_summary(data, game_state);
    let mut y = 126.0;
    if button(y, &priority.action_hint, true) {
        return Some(action_from_action_hint(data, &priority.action_hint));
    }
    y += BUTTON_H + BUTTON_GAP;
    let rows = [
        (
            &data.ui_text.common.guild_jobs_button,
            UiAction::OpenGuildHallManagement,
            &data.ui_text.common.guest_desk_button,
            UiAction::OpenContractDesk,
        ),
        (
            &data.ui_text.common.chamber_button,
            UiAction::OpenHatcheryManagement,
            &data.ui_text.common.expedition_desk_button,
            UiAction::OpenExpeditionPlanning,
        ),
        (
            &data.ui_text.common.town_planner_button,
            UiAction::OpenTownManagement,
            &data.ui_text.common.journal_button,
            UiAction::OpenJournal,
        ),
    ];
    for (left, left_action, right, right_action) in rows {
        let (left_clicked, right_clicked) = paired_button(y, left, right);
        if left_clicked {
            return Some(left_action);
        }
        if right_clicked {
            return Some(right_action);
        }
        y += BUTTON_H + BUTTON_GAP;
    }
    if button(y, &data.ui_text.common.end_day_button, true) {
        return Some(UiAction::ResolveDay);
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}

fn draw_mobile_guild(
    data: &GameData,
    state: &crate::state::GuildHallManagementState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.guild_hall_management;
    draw_header(&ui.title, &ui.subtitle);
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    let mut y = 126.0;
    if let Some(monster) = game_state.monsters.first() {
        let room_label = data
            .guild_rooms
            .rooms
            .iter()
            .find(|room| room.id == state.selected_room_id)
            .map(|room| room.name.as_str())
            .unwrap_or(&state.selected_room_id);
        let assign_label = format!("{}: {}", ui.assign_button, room_label);
        if button(y, &assign_label, true) {
            return Some(UiAction::AssignMonsterToRoom(
                monster.id.clone(),
                state.selected_room_id.clone(),
            ));
        }
        y += BUTTON_H + BUTTON_GAP;
        if button(y, &data.ui_text.common.rest_button, false) {
            return Some(UiAction::AssignMonsterToRest(monster.id.clone()));
        }
        y += BUTTON_H + BUTTON_GAP;
        if button(y, &data.ui_text.common.idle_button, false) {
            return Some(UiAction::AssignMonsterToIdle(monster.id.clone()));
        }
        y += BUTTON_H + BUTTON_GAP;
        if button(y, &data.ui_text.town_overview.monster_profile_button, false) {
            return Some(UiAction::OpenMonsterProfile(monster.id.clone()));
        }
    }
    y += BUTTON_H + BUTTON_GAP;
    if button(y, &data.ui_text.common.return_to_town_button, false) {
        return Some(UiAction::ReturnToTownOverview);
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}

fn draw_mobile_contracts(
    data: &GameData,
    state: &crate::state::ContractDeskState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.contract_desk;
    draw_header(&ui.title, &ui.subtitle);
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    let mut y = 126.0;
    let Some(request) = state
        .selected_request_id
        .as_ref()
        .and_then(|id| {
            game_state
                .active_contracts
                .iter()
                .find(|request| &request.request_id == id)
        })
        .or_else(|| game_state.active_contracts.first())
    else {
        return draw_mobile_simple_screen(
            data,
            &ui.no_requests_title,
            &ui.no_active_requests_message,
            UiAction::ReturnToTownOverview,
            &data.ui_text.common.return_to_town_button,
            last_error,
        );
    };
    if state.selected_request_id.is_none() {
        if button(y, &request.guest_name, true) {
            return Some(UiAction::SelectContractRequest(request.request_id.clone()));
        }
    } else if let Some(monster) = game_state.monsters.first() {
        let outcome = crate::engine::contract_service_outcome(data, game_state, request, monster);
        let report =
            crate::engine::evaluate_contract_eligibility(data, game_state, request, monster);
        if outcome != crate::engine::ContractServiceOutcome::Full {
            let label = if outcome == crate::engine::ContractServiceOutcome::Partial {
                &ui.half_pay_label
            } else {
                &ui.blocked_label
            };
            draw_body_text_in_box(
                &format!("{label}: {}", report.failure_reasons.join(" ")),
                MARGIN,
                y,
                content_width(),
                72.0,
                16.0,
                theme::WARNING,
            );
            y += 80.0;
        }
        if request.assigned_monster_id.is_some() {
            if button(y, &ui.clear_assignment_button, false) {
                return Some(UiAction::ClearGuestAssignment(request.request_id.clone()));
            }
            y += BUTTON_H + BUTTON_GAP;
        }
        if request.assigned_monster_id.as_ref() != Some(&monster.id)
            && outcome != crate::engine::ContractServiceOutcome::Refused
        {
            if button(y, &data.ui_text.common.assign_button, true) {
                return Some(UiAction::AssignMonsterToGuest(
                    request.request_id.clone(),
                    monster.id.clone(),
                ));
            }
            y += BUTTON_H + BUTTON_GAP;
        }
        if button(y, &ui.decline_contract_button, false) {
            return Some(UiAction::DeclineContract(request.request_id.clone()));
        }
    }
    y += BUTTON_H + BUTTON_GAP;
    if button(y, &data.ui_text.common.return_to_town_button, false) {
        return Some(UiAction::ReturnToTownOverview);
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}

fn draw_mobile_hatchery(
    data: &GameData,
    state: &crate::state::HatcheryManagementState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.hatchery_management;
    draw_header(&ui.title, &ui.subtitle);
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    let Some(egg) = state
        .selected_egg_id
        .as_ref()
        .and_then(|id| game_state.egg_inventory.iter().find(|egg| &egg.id == id))
        .or_else(|| game_state.egg_inventory.first())
    else {
        draw_body_text_in_box(
            &ui.no_eggs_message,
            MARGIN,
            128.0,
            content_width(),
            60.0,
            16.0,
            theme::TEXT_BODY,
        );
        return None;
    };
    let mut y = 128.0;
    let visible_eggs = 5;
    let max_scroll = game_state.egg_inventory.len().saturating_sub(visible_eggs);
    if state.inventory_scroll > 0 && button(y, &ui.scroll_previous_button, false) {
        return Some(UiAction::ShowHatcheryInventoryPage(
            state.inventory_scroll.saturating_sub(1),
        ));
    }
    if state.inventory_scroll < max_scroll {
        y += BUTTON_H + BUTTON_GAP;
        if button(y, &ui.scroll_next_button, false) {
            return Some(UiAction::ShowHatcheryInventoryPage(
                (state.inventory_scroll + 1).min(max_scroll),
            ));
        }
    }
    y += BUTTON_H + BUTTON_GAP;
    if state.selected_egg_id.is_none() {
        if button(y, &ui.select_button, true) {
            return Some(UiAction::SelectChamberEgg(egg.id.clone()));
        }
    } else if let Some(monster) = game_state.monsters.first() {
        if let Some(species_id) = state.selected_replacement_species_id.as_ref() {
            if button(y, &ui.replace_button, true) {
                return Some(UiAction::SelectHatchReplacement(
                    egg.id.clone(),
                    species_id.clone(),
                    monster.id.clone(),
                ));
            }
        } else if button(y, &ui.hatch_button, true) {
            return Some(UiAction::HatchSelectedEgg(egg.id.clone(), None));
        }
        y += BUTTON_H + BUTTON_GAP;
        if button(y, &ui.sell_button, false) {
            return Some(UiAction::ConvertEgg(
                egg.id.clone(),
                crate::state::EggConversionKind::Sell,
            ));
        }
    }
    y += BUTTON_H + BUTTON_GAP;
    if button(y, &data.ui_text.common.return_to_town_button, false) {
        return Some(UiAction::ReturnToTownOverview);
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}

fn draw_mobile_expedition(
    data: &GameData,
    state: &crate::state::ExpeditionPlanningState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.expedition_planning;
    draw_header(&ui.title, &ui.subtitle);
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    let mut y = 126.0;
    let Some(floor) = data
        .floors
        .floors
        .iter()
        .find(|floor| floor.id == state.selected_floor_id)
        .or_else(|| data.floors.floors.first())
    else {
        draw_status(last_error, y);
        return None;
    };
    if state.selected_floor_id.is_empty() {
        if button(y, &floor.name, true) {
            return Some(UiAction::SelectExpeditionFloor(floor.id.clone()));
        }
    } else if let Some(monster) = game_state.monsters.first() {
        if button(y, &ui.assign_button, true) {
            return Some(UiAction::AssignMonsterToExpedition(
                monster.id.clone(),
                floor.id.clone(),
            ));
        }
        y += BUTTON_H + BUTTON_GAP;
        if button(y, &ui.rest_button, false) {
            return Some(UiAction::AssignMonsterToRest(monster.id.clone()));
        }
        y += BUTTON_H + BUTTON_GAP;
        if button(y, &ui.idle_button, false) {
            return Some(UiAction::AssignMonsterToIdle(monster.id.clone()));
        }
    }
    y += BUTTON_H + BUTTON_GAP;
    if button(y, &data.ui_text.common.return_to_town_button, false) {
        return Some(UiAction::ReturnToTownOverview);
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}

fn draw_mobile_journal(
    data: &GameData,
    state: &crate::state::JournalState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.journal;
    draw_header(&ui.title, &ui.subtitle);
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    let visible_rows = 8;
    let max_scroll = game_state.event_log.len().saturating_sub(visible_rows);
    let mut y = 126.0;
    if state.event_log_scroll > 0 && button(y, &ui.scroll_newer_button, false) {
        return Some(UiAction::ShowJournalPage(
            state.event_log_scroll.saturating_sub(visible_rows),
        ));
    }
    y += BUTTON_H + BUTTON_GAP;
    if state.event_log_scroll < max_scroll && button(y, &ui.scroll_older_button, false) {
        return Some(UiAction::ShowJournalPage(
            (state.event_log_scroll + visible_rows).min(max_scroll),
        ));
    }
    y += BUTTON_H + BUTTON_GAP;
    if button(y, &data.ui_text.common.return_to_town_button, false) {
        return Some(UiAction::ReturnToTownOverview);
    }
    draw_status(last_error, y + BUTTON_H + BUTTON_GAP);
    None
}

fn draw_mobile_simple_screen(
    data: &GameData,
    title: &str,
    subtitle: &str,
    action: UiAction,
    action_label: &str,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_header(title, subtitle);
    if draw_settings_button(data) {
        return Some(UiAction::OpenSettings);
    }
    if button(140.0, action_label, true) {
        return Some(action);
    }
    if button(
        140.0 + BUTTON_H + BUTTON_GAP,
        &data.ui_text.common.return_to_town_button,
        false,
    ) {
        return Some(UiAction::ReturnToTownOverview);
    }
    draw_status(last_error, 140.0 + (BUTTON_H + BUTTON_GAP) * 2.0);
    None
}

fn draw_mobile_ending(data: &GameData, last_error: Option<&str>) -> Option<UiAction> {
    let ui = &data.ui_text.campaign_ending;
    draw_header(&ui.title, &ui.subtitle);
    if button(140.0, &ui.continue_button, true) {
        return Some(UiAction::ContinueTheHall);
    }
    if button(140.0 + BUTTON_H + BUTTON_GAP, &ui.main_menu_button, false) {
        return Some(UiAction::ReturnToMainMenu);
    }
    if button(
        140.0 + (BUTTON_H + BUTTON_GAP) * 2.0,
        &ui.credits_button,
        false,
    ) {
        return Some(UiAction::OpenCredits);
    }
    draw_status(last_error, 140.0 + (BUTTON_H + BUTTON_GAP) * 3.0);
    None
}

pub struct MobilePhaseView<'a> {
    pub data: Option<&'a GameData>,
    pub phase: &'a GamePhase,
    pub game_state: Option<&'a GameState>,
    pub last_error: Option<&'a str>,
    pub settings_open: bool,
    pub app_settings: Option<&'a AppSettings>,
    pub settings_status: Option<&'a str>,
    pub can_quit: bool,
    pub can_return_to_main_menu: bool,
}

pub fn draw_mobile_phase(view: MobilePhaseView<'_>) -> Option<UiAction> {
    let MobilePhaseView {
        data,
        phase,
        game_state,
        last_error,
        settings_open,
        app_settings,
        settings_status,
        can_quit,
        can_return_to_main_menu,
    } = view;
    if settings_open {
        if let (Some(data), Some(settings)) = (data, app_settings) {
            return mobile_intro::draw_mobile_settings(
                data,
                settings,
                can_quit,
                can_return_to_main_menu,
                settings_status,
            );
        }
        return None;
    }
    let data = data?;
    match phase {
        GamePhase::Loading(_) => {
            draw_body_text(
                &data.ui_text.game_flow.mobile_loading_message,
                MARGIN,
                84.0,
                18.0,
                theme::TEXT_BODY,
            );
            None
        }
        GamePhase::MainMenu(state) => mobile_intro::draw_mobile_main_menu(data, state, last_error),
        GamePhase::OpeningChapter(state) => {
            mobile_intro::draw_mobile_opening(data, state, last_error)
        }
        GamePhase::TownOverview(_) => {
            game_state.and_then(|state| draw_mobile_town(data, state, last_error))
        }
        GamePhase::GuildHallManagement(state) => {
            game_state.and_then(|game_state| draw_mobile_guild(data, state, game_state, last_error))
        }
        GamePhase::ContractDesk(state) => game_state
            .and_then(|game_state| draw_mobile_contracts(data, state, game_state, last_error)),
        GamePhase::HatcheryManagement(state) => game_state
            .and_then(|game_state| draw_mobile_hatchery(data, state, game_state, last_error)),
        GamePhase::ExpeditionPlanning(state) => game_state
            .and_then(|game_state| draw_mobile_expedition(data, state, game_state, last_error)),
        GamePhase::Journal(state) => game_state
            .and_then(|game_state| draw_mobile_journal(data, state, game_state, last_error)),
        GamePhase::MonsterProfile(state) => draw_mobile_simple_screen(
            data,
            &data.ui_text.monster_profile.profile_summary_panel_title,
            &data.ui_text.monster_profile.subtitle,
            UiAction::ReleaseMonster(state.selected_monster_id.clone()),
            &data.ui_text.monster_profile.release_button,
            last_error,
        ),
        GamePhase::TownManagement(state) => draw_mobile_simple_screen(
            data,
            &data.ui_text.town_management.title,
            &data.ui_text.town_management.subtitle,
            UiAction::PurchaseBuilding(state.selected_building_id.clone()),
            &data.ui_text.town_management.build_selected_button,
            last_error,
        ),
        GamePhase::HatchReveal(_) => draw_mobile_simple_screen(
            data,
            &data.ui_text.hatch_reveal.title,
            &data.ui_text.hatch_reveal.subtitle,
            UiAction::ContinueAfterHatch,
            &data.ui_text.hatch_reveal.continue_button,
            last_error,
        ),
        GamePhase::DayResults(_) => draw_mobile_simple_screen(
            data,
            &data.ui_text.day_results.event_log_panel_title,
            &data.ui_text.day_results.subtitle_template,
            UiAction::ContinueAfterResults,
            &data.ui_text.day_results.continue_button,
            last_error,
        ),
        GamePhase::CampaignEnding => draw_mobile_ending(data, last_error),
        GamePhase::Credits => draw_mobile_simple_screen(
            data,
            &data.ui_text.credits.title,
            &data.ui_text.credits.subtitle,
            UiAction::ReturnToEnding,
            &data.ui_text.credits.return_button,
            last_error,
        ),
    }
}
