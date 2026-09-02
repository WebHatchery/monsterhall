//! Positive campaign completion rules and one-time ceremony reward.

use crate::state::{CampaignCompletionState, GameState};

pub const CROWN_FLOOR_ID: &str = "crown_of_the_worldroot";
pub const CARTOGRAPHER_REQUEST_ID: &str = "crown_opening_audience";
pub const BELLWARDEN_REQUEST_ID: &str = "fourfold_anchor_protocol";
pub const FINAL_DEBT_ID: &str = "founders_due_7";
pub const CROWN_SEED_RELIC_ID: &str = "crown_seed";

const COMPLETION_LOG_ENTRY: &str = "The last note is paid. The Crown answers without closing. Monsterhall no longer borrows its right to exist; the Hall Beyond the Crown keeps the road open.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CampaignRequirements {
    pub crown_expedition_succeeded: bool,
    pub cartographer_request_completed: bool,
    pub bellwarden_request_completed: bool,
    pub final_debt_paid: bool,
}

impl CampaignRequirements {
    pub fn are_complete(self) -> bool {
        self.crown_expedition_succeeded
            && self.cartographer_request_completed
            && self.bellwarden_request_completed
            && self.final_debt_paid
    }
}

pub fn campaign_requirements(game_state: &GameState) -> CampaignRequirements {
    let completed_requests = &game_state.story_progress.completed_contract_template_ids;
    CampaignRequirements {
        crown_expedition_succeeded: game_state
            .town
            .floor_surveys
            .iter()
            .any(|survey| survey.floor_id == CROWN_FLOOR_ID && survey.surveys > 0),
        cartographer_request_completed: completed_requests
            .iter()
            .any(|id| id == CARTOGRAPHER_REQUEST_ID),
        bellwarden_request_completed: completed_requests
            .iter()
            .any(|id| id == BELLWARDEN_REQUEST_ID),
        final_debt_paid: game_state.debt.is_none()
            && game_state
                .story_progress
                .paid_debt_milestone_ids
                .iter()
                .any(|id| id == FINAL_DEBT_ID),
    }
}

/// Awards and records the positive ending once. A foreclosure always wins a
/// race with completion, and a completed campaign is idempotent forever after.
pub fn try_complete_campaign(game_state: &mut GameState, completion_day: u32) -> bool {
    if game_state.campaign_failure.is_some()
        || game_state.campaign_completion.is_some()
        || !campaign_requirements(game_state).are_complete()
    {
        return false;
    }

    game_state.campaign_completion = Some(CampaignCompletionState {
        day: completion_day,
    });
    if !game_state
        .town
        .discovered_relic_ids
        .iter()
        .any(|id| id == CROWN_SEED_RELIC_ID)
    {
        game_state
            .town
            .discovered_relic_ids
            .push(CROWN_SEED_RELIC_ID.to_owned());
    }
    game_state.event_log.push(COMPLETION_LOG_ENTRY.to_owned());
    true
}

#[cfg(test)]
mod tests;
