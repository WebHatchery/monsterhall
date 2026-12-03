//! Internal journal module.

use macroquad::prelude::{screen_height, screen_width};

use crate::data::GameData;
use crate::state::{GameState, JournalState};
use crate::ui::actions::UiAction;
use crate::ui::art::{draw_backdrop, BackdropKind};
use crate::ui::chrome::{
    draw_inline_status, draw_screen_header, draw_standard_gameplay_footer, draw_tier_panel,
    draw_top_utility_bar, PanelTier,
};
use crate::ui::core::{
    draw_body_text, draw_body_text_in_box, draw_wrapped_lines_in_box, primary_button,
    scaled_font_size, scaled_spacing, secondary_button,
};
use crate::ui::feedback::draw_inline_error;
use crate::ui::layout;
use crate::ui::screens::journal_relics::{
    discovered_relic_count, relic_archive_lines, relic_archive_page_count, relic_archive_page_size,
};
use crate::ui::theme;
use crate::ui::view_models::{
    action_from_action_hint, campaign_progress_lines, daily_priority_summary, fill_template,
    onboarding_lines,
};

pub fn draw_journal(
    data: &GameData,
    journal_state: &JournalState,
    game_state: &GameState,
    last_error: Option<&str>,
) -> Option<UiAction> {
    draw_backdrop(BackdropKind::Town);

    let ui = &data.ui_text.journal;
    let left_margin = layout::OUTER_MARGIN;
    let content_width = screen_width() - left_margin * 2.0;
    let top_y = 92.0;
    let upper_panel_h = 212.0;
    let panel_gap = layout::SECTION_GAP;
    let left_panel_w = 448.0;
    let right_panel_w = content_width - left_panel_w - panel_gap;
    let archive_w = 520.0_f32.min(right_panel_w * 0.42);
    let guidance_w = right_panel_w - archive_w - panel_gap;
    let guidance_x = left_margin + left_panel_w + panel_gap;
    let archive_x = guidance_x + guidance_w + panel_gap;
    let relics_per_page = relic_archive_page_size(archive_w);
    let footer_y = screen_height() - layout::FOOTER_BOTTOM_MARGIN - layout::FOOTER_H;
    let (_, log_y, _, log_h) = log_rect();

    if let Some(action) = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu)
    {
        return Some(action);
    }
    draw_screen_header(&ui.title, &ui.subtitle);

    let priority = daily_priority_summary(data, game_state);
    let (guidance_title, guidance_lines) = if game_state.story_progress.first_client_completed {
        (
            ui.campaign_progress_title.as_str(),
            campaign_progress_lines(data, game_state),
        )
    } else {
        (
            ui.guidance_panel_title.as_str(),
            onboarding_lines(data, game_state),
        )
    };
    draw_tier_panel(
        left_margin,
        top_y,
        left_panel_w,
        upper_panel_h,
        Some(&ui.current_priority_panel_title),
        PanelTier::Primary,
        true,
    );
    draw_inline_status(
        left_margin + layout::PANEL_PADDING,
        top_y + 50.0,
        left_panel_w - layout::PANEL_PADDING * 2.0,
        &format!("{}: {}", ui.priority_label, priority.title),
        priority.color,
    );
    draw_body_text_in_box(
        &priority.detail,
        left_margin + layout::PANEL_PADDING,
        top_y + 92.0,
        left_panel_w - layout::PANEL_PADDING * 2.0,
        64.0,
        17.0,
        theme::TEXT_BODY,
    );
    if primary_button(
        left_margin + layout::PANEL_PADDING,
        top_y + upper_panel_h - 54.0,
        168.0,
        layout::PRIMARY_BUTTON_H,
        &priority.action_hint,
    ) {
        return Some(action_from_action_hint(data, &priority.action_hint));
    }

    draw_tier_panel(
        guidance_x,
        top_y,
        guidance_w,
        upper_panel_h,
        Some(guidance_title),
        PanelTier::Support,
        false,
    );
    draw_wrapped_lines_in_box(
        &guidance_lines,
        guidance_x + layout::PANEL_PADDING,
        top_y + 52.0,
        guidance_w - layout::PANEL_PADDING * 2.0,
        upper_panel_h - 72.0,
        16.0,
        theme::TEXT_BODY,
    );

    let discovered_relic_count = discovered_relic_count(data, game_state);
    let archive_pages = relic_archive_page_count(discovered_relic_count, relics_per_page);
    let archive_page = journal_state
        .relic_archive_page
        .min(archive_pages.saturating_sub(1));
    let relic_lines = relic_archive_lines(data, game_state, archive_page, relics_per_page);
    let archive_title = fill_template(
        &ui.relic_archive_title_template,
        &[
            ("{found}", discovered_relic_count.to_string()),
            ("{total}", data.relics.relics.len().to_string()),
        ],
    );
    draw_tier_panel(
        archive_x,
        top_y,
        archive_w,
        upper_panel_h,
        Some(&archive_title),
        PanelTier::Support,
        false,
    );
    draw_wrapped_lines_in_box(
        if relic_lines.is_empty() {
            std::slice::from_ref(&ui.relic_archive_empty_message)
        } else {
            &relic_lines
        },
        archive_x + layout::PANEL_PADDING,
        top_y + 52.0,
        archive_w - layout::PANEL_PADDING * 2.0,
        upper_panel_h - 98.0,
        14.0,
        theme::TEXT_BODY,
    );
    if discovered_relic_count > relics_per_page {
        let pager_y = top_y + upper_panel_h - 38.0;
        if archive_page > 0
            && secondary_button(
                archive_x + layout::PANEL_PADDING,
                pager_y,
                78.0,
                26.0,
                &ui.relic_archive_previous_button,
            )
        {
            return Some(UiAction::ShowRelicArchivePage(archive_page - 1));
        }
        let page_label = fill_template(
            &ui.relic_archive_page_template,
            &[
                ("{page}", (archive_page + 1).to_string()),
                ("{pages}", archive_pages.to_string()),
            ],
        );
        draw_body_text(
            &page_label,
            archive_x + archive_w * 0.5 - 34.0,
            pager_y + 18.0,
            13.0,
            theme::TEXT_MUTED,
        );
        if archive_page + 1 < archive_pages
            && secondary_button(
                archive_x + archive_w - layout::PANEL_PADDING - 62.0,
                pager_y,
                62.0,
                26.0,
                &ui.relic_archive_next_button,
            )
        {
            return Some(UiAction::ShowRelicArchivePage(archive_page + 1));
        }
    }

    draw_tier_panel(
        left_margin,
        log_y,
        content_width,
        log_h,
        Some(&ui.event_log_panel_title),
        PanelTier::Support,
        false,
    );

    // Only the rows on screen are built, and this used to reverse-clone the entire
    // campaign log to find them — every frame the journal was open. The log is
    // never trimmed and grows about twelve entries a day, so a day-365 save
    // holds ~4,600 of them: roughly 4,600 string allocations per frame to
    // display a dozen. `rev()` on a slice iterator is free, so the window is
    // taken directly and only what is drawn is cloned.
    let visible_rows = visible_rows();
    let max_scroll = game_state.event_log.len().saturating_sub(visible_rows);
    let start_index = journal_state.event_log_scroll.min(max_scroll);
    let visible_events = if game_state.event_log.is_empty() {
        vec![ui.recent_events_empty_message.clone()]
    } else {
        game_state
            .event_log
            .iter()
            .rev()
            .skip(start_index)
            .take(visible_rows)
            .cloned()
            .collect::<Vec<_>>()
    };
    draw_wrapped_lines_in_box(
        &visible_events,
        left_margin + layout::PANEL_PADDING,
        log_y + 52.0,
        content_width - layout::PANEL_PADDING * 2.0,
        log_h - LOG_CHROME_H,
        LOG_FONT_SIZE,
        theme::TEXT_BODY,
    );

    if start_index > 0 {
        draw_body_text(
            &ui.scroll_up_message,
            left_margin + layout::PANEL_PADDING,
            log_y + 28.0,
            14.0,
            theme::TEXT_MUTED,
        );
        if secondary_button(
            left_margin + content_width - layout::PANEL_PADDING - 96.0,
            log_y + 14.0,
            96.0,
            26.0,
            &ui.scroll_newer_button,
        ) {
            return Some(UiAction::ShowJournalPage(
                start_index.saturating_sub(visible_rows),
            ));
        }
    }
    if start_index < max_scroll {
        draw_body_text(
            &ui.scroll_down_message,
            left_margin + layout::PANEL_PADDING,
            log_y + log_h - 16.0,
            14.0,
            theme::TEXT_MUTED,
        );
        if secondary_button(
            left_margin + content_width - layout::PANEL_PADDING - 96.0,
            log_y + log_h - 38.0,
            96.0,
            26.0,
            &ui.scroll_older_button,
        ) {
            return Some(UiAction::ShowJournalPage(
                (start_index + visible_rows).min(max_scroll),
            ));
        }
    } else if game_state.event_log.len() >= data.config.persistence.max_event_log_entries
        && data.config.persistence.max_event_log_entries > 0
    {
        // The log is bounded now, and a bound nobody mentions reads as a
        // campaign that began later than it did — the same silent clipping the
        // day report was fixed for. This is the bottom of the list, so it is
        // where the truth about it belongs.
        draw_body_text(
            &fill_template(
                &ui.log_trimmed_message,
                &[(
                    "{count}",
                    data.config.persistence.max_event_log_entries.to_string(),
                )],
            ),
            left_margin + layout::PANEL_PADDING,
            log_y + log_h - 16.0,
            14.0,
            theme::TEXT_MUTED,
        );
    }

    if let Some(action) = draw_standard_gameplay_footer(
        data,
        left_margin,
        footer_y,
        content_width,
        Some(UiAction::OpenJournal),
    ) {
        return Some(action);
    }

    if let Some(error_message) = last_error {
        draw_inline_error(left_margin, footer_y - 30.0, content_width, error_message);
    }

    None
}

/// Vertical space the log panel spends on its title and its two scroll hints.
const LOG_CHROME_H: f32 = 92.0;
/// Font size and line gap the log is drawn with, which together give a row.
const LOG_FONT_SIZE: f32 = 16.0;
const LOG_LINE_GAP: f32 = 6.0;

/// Entries the event log shows at once.
///
/// Was a hardcoded `12` — the same mistake the hatchery's egg column made with
/// its hardcoded `4`. The panel's height follows the window, so at 1080p it
/// drew twelve rows into a band that holds around thirty and left two thirds of
/// the screen empty, on the screen whose whole purpose is reading the log. That
/// also tripled how far the player had to scroll through a campaign log that
/// reaches ~4,600 entries.
pub fn visible_rows() -> usize {
    let (_, _, _, log_h) = log_rect();
    let row_h = scaled_font_size(LOG_FONT_SIZE) + scaled_spacing(LOG_LINE_GAP);
    (((log_h - LOG_CHROME_H) / row_h).floor() as usize).max(1)
}

/// Where the event log panel sits. Shared with the mouse-wheel handler, which
/// used to carry its own fixed copy — 720px tall against a panel that follows
/// the window, so the wheel scrolled the log from over the footer.
pub fn log_rect() -> (f32, f32, f32, f32) {
    let left_margin = layout::OUTER_MARGIN;
    let content_width = screen_width() - left_margin * 2.0;
    let footer_y = screen_height() - layout::FOOTER_BOTTOM_MARGIN - layout::FOOTER_H;
    let log_y = 92.0 + 212.0 + layout::SECTION_GAP;
    let log_h = (footer_y - log_y - layout::SECTION_GAP).max(260.0);
    (left_margin, log_y, content_width, log_h)
}
