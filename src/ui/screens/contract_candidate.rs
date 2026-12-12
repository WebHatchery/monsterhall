//! Compare only the requirements relevant to this offer.
use crate::{
    data::GameData,
    engine::{self, ContractServiceOutcome as Outcome},
    state::{CompanionJobState, CompanionState, ContractState, GameState, MatchFilter},
    ui::view_models::{room_name_by_id, species_name_by_id},
};

pub(super) struct Check {
    pub label: String,
    pub need: String,
    pub actual: String,
    pub met: bool,
}

pub(super) fn requirements(
    data: &GameData,
    game: &GameState,
    request: &ContractState,
    candidate: Option<&CompanionState>,
) -> Vec<Check> {
    let ui = &data.ui_text.contract_desk;
    let mut rows = Vec::new();
    if !game
        .town
        .unlocked_room_ids
        .contains(&request.requested_room_id)
    {
        rows.push(Check {
            label: room_name_by_id(data, &request.requested_room_id),
            need: ui.open.clone(),
            actual: ui.locked.clone(),
            met: false,
        });
    }
    if !request.required_species_ids.is_empty() {
        let met = candidate.is_some_and(|m| request.required_species_ids.contains(&m.species_id));
        rows.push(Check {
            label: request
                .required_species_ids
                .iter()
                .map(|id| species_name_by_id(data, id))
                .collect::<Vec<_>>()
                .join(ui.either.as_str()),
            need: ui.species.clone(),
            actual: if candidate.is_none() {
                "-"
            } else if met {
                ui.yes.as_str()
            } else {
                ui.no.as_str()
            }
            .into(),
            met,
        });
    }
    let mut number = |label: &str, required: u32, current: u32| {
        if required > 0 {
            rows.push(Check {
                label: label.into(),
                need: required.to_string(),
                actual: if candidate.is_some() {
                    current.to_string()
                } else {
                    "-".into()
                },
                met: candidate.is_some() && current >= required,
            });
        }
    };
    let empty = CompanionState::default();
    let monster = candidate.unwrap_or(&empty);
    number(
        ui.stars.as_str(),
        request.minimum_quality_rank.max(1).into(),
        monster.quality_rank.into(),
    );
    for id in engine::SKILL_IDS {
        number(
            engine::format_skill_name(id),
            engine::required_skill_value(&request.required_skill_thresholds, id),
            engine::companion_skill_value(&monster.skills, id),
        );
    }
    for id in engine::WORK_HISTORY_IDS {
        number(
            engine::work_history_label(id),
            engine::required_work_history_value(&request.required_work_history_thresholds, id),
            engine::work_history_value(&monster.work_history, id),
        );
    }
    rows
}

pub(super) struct Candidate<'a> {
    pub monster: &'a CompanionState,
    pub outcome: Outcome,
    pub assigned: bool,
    pub note: String,
}
impl Candidate<'_> {
    pub fn matches(&self, filter: MatchFilter) -> bool {
        match filter {
            MatchFilter::All => true,
            MatchFilter::Eligible => self.outcome == Outcome::Full,
            MatchFilter::Partial => self.outcome == Outcome::Partial,
        }
    }
}
pub(super) fn candidates<'a>(
    data: &GameData,
    game: &'a GameState,
    request: &ContractState,
) -> Vec<Candidate<'a>> {
    let ui = &data.ui_text.contract_desk;
    let mut team: Vec<_> = game
        .monsters
        .iter()
        .map(|m| {
            let assigned = request.assigned_monster_id.as_ref() == Some(&m.id);
            let booked = !assigned && engine::is_booked_for_contract(game, &m.id);
            let outcome = if booked {
                Outcome::Refused
            } else {
                engine::contract_service_outcome(data, game, request, m)
            };
            let note = if booked {
                ui.booked.clone()
            } else {
                match &m.current_job {
                    CompanionJobState::OnExpedition { .. } => ui.expedition.clone(),
                    _ if outcome == Outcome::Refused || assigned => String::new(),
                    CompanionJobState::Resting => ui.rest.clone(),
                    CompanionJobState::GuildJob { room_id } => {
                        ui.leaves.replace("{room}", &room_name_by_id(data, room_id))
                    }
                    _ => String::new(),
                }
            };
            Candidate {
                monster: m,
                outcome,
                assigned,
                note,
            }
        })
        .collect();
    team.sort_by_key(|c| {
        (
            !c.assigned,
            match c.outcome {
                Outcome::Full => 0,
                Outcome::Partial => 1,
                Outcome::Refused => 2,
            },
        )
    });
    team
}
