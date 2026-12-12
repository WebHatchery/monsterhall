//! Candidate cards preview a match without committing to the work.
use super::{
    contract_desk::{card_surface, Board},
    expedition_planning_layout::*,
    expedition_planning_sections::list,
};
use crate::{
    engine::ContractServiceOutcome as Outcome,
    state::{ContractDeskState, MatchFilter as Filter},
    ui::{actions::UiAction, art::draw_species_portrait, view_models::species_name_by_id},
};
use macroquad::prelude::*;
use macroquad_toolkit::input::was_clicked_rect;

pub(super) fn team_area(r: Rect) -> Rect {
    Rect::new(r.x + 12., r.y + 110., r.w - 24., r.h - 122.)
}
pub(super) fn team_step(r: Rect) -> f32 {
    if r.h > 700. && r.w > 490. {
        188.
    } else {
        142.
    }
}

pub(super) fn draw_team(b: &Board, s: &ContractDeskState) -> Option<UiAction> {
    let ui = &b.data.ui_text.contract_desk;
    let r = b.layout.right;
    panel(r, PAPER);
    line(
        Rect::new(r.x + 16., r.y + 10., r.w - 32., 40.),
        ui.companions.as_str(),
        21.,
        INK,
    );
    let w = (r.w - 32.) / 3.;
    for (i, (label, filter)) in [
        (ui.eligible_label.as_str(), Filter::Eligible),
        (ui.half_pay_label.as_str(), Filter::Partial),
        (ui.all.as_str(), Filter::All),
    ]
    .into_iter()
    .enumerate()
    {
        let tab = Rect::new(r.x + 12. + i as f32 * (w + 4.), r.y + 52., w, 44.);
        if button(
            tab,
            &format!("{label} ({})", b.count(filter)),
            b.filter == filter,
        ) {
            return Some(UiAction::FilterCandidates(filter));
        }
    }
    let team: Vec<_> = b.team.iter().filter(|c| c.matches(b.filter)).collect();
    let area = team_area(r);
    if team.is_empty() {
        let msg = if b.team.is_empty() {
            ui.no_roster.as_str()
        } else {
            ui.no_matches.as_str()
        };
        line(area, msg, 17., SOFT);
    }
    list(area, &s.team, team.len(), 1, team_step(r), |i, card| {
        let c = team[i];
        let m = c.monster;
        card_surface(card, b.selected.as_ref() == Some(&m.id), true);
        let size = (card.h - 20.).min(card.w * 0.36);
        draw_species_portrait(
            b.data,
            m,
            card.x + 12.,
            card.y + (card.h - size) / 2.,
            size,
            size,
        );
        let x = card.x + size + 24.;
        let w = card.right() - x - 6.;
        let step = (card.h - 16.) / 4.;
        let row = |index: f32| Rect::new(x, card.y + 8. + index * step, w, step + 3.);
        line(row(0.), &m.name, if step > 34. { 22. } else { 18. }, INK);
        line(
            row(1.),
            &species_name_by_id(b.data, &m.species_id),
            16.,
            SOFT,
        );
        let (label, color) = match c.outcome {
            Outcome::Full => (ui.eligible_label.as_str(), GOOD),
            Outcome::Partial => (ui.half_pay_label.as_str(), LIGHT),
            Outcome::Refused => (ui.blocked_label.as_str(), ALERT),
        };
        line(row(2.), label, 17., color);
        let note = if c.assigned {
            ui.assigned_button.as_str()
        } else if c.note.is_empty() && b.selected.as_ref() == Some(&m.id) {
            ""
        } else if c.note.is_empty() {
            ui.compare.as_str()
        } else {
            &c.note
        };
        line(row(3.), note, 15., SOFT);
        was_clicked_rect(card).then(|| UiAction::PreviewCandidate(m.id.clone()))
    })
}
