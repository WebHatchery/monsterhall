//! The desk shares the expedition planner's three panes and touch lists.
use super::{
    contract_candidate::{candidates, Candidate},
    contract_desk_candidates::{draw_team, team_area, team_step},
    contract_desk_sections::Terms,
    expedition_planning_layout::*,
    expedition_planning_sections::list,
};
use crate::{
    data::GameData,
    state::{
        ContractDeskState, ContractState, ContractStatus, ContractView as View, GameState,
        MatchFilter as Filter,
    },
    ui::{
        actions::UiAction,
        chrome::{draw_standard_gameplay_footer, draw_top_utility_bar},
        theme,
        view_models::guest_status_label,
    },
};
use macroquad::prelude::*;
use macroquad_toolkit::input::{is_hovered_rect, was_clicked_rect};

pub(super) struct Board<'a> {
    pub data: &'a GameData,
    pub game: &'a GameState,
    pub request: Option<&'a ContractState>,
    offers: Vec<&'a ContractState>,
    accepted: bool,
    pub filter: Filter,
    pub team: Vec<Candidate<'a>>,
    pub selected: Option<String>,
    pub layout: Layout,
}

impl<'a> Board<'a> {
    fn new(data: &'a GameData, game: &'a GameState, s: &ContractDeskState) -> Self {
        let request = game
            .active_contracts
            .iter()
            .find(|r| Some(&r.request_id) == s.selected_request_id.as_ref())
            .or_else(|| game.active_contracts.first());
        let accepted = request.is_some_and(|r| matches!(r.status, ContractStatus::Accepted));
        let offers = game
            .active_contracts
            .iter()
            .filter(|r| matches!(r.status, ContractStatus::Accepted) == accepted)
            .collect();
        let team = request
            .map(|r| candidates(data, game, r))
            .unwrap_or_default();
        let filter = s.filter.unwrap_or_else(|| {
            if team.first().is_some_and(|c| c.matches(Filter::Eligible)) {
                Filter::Eligible
            } else {
                Filter::All
            }
        });
        let selected = team
            .iter()
            .find(|c| c.matches(filter) && Some(&c.monster.id) == s.candidate_id.as_ref())
            .or_else(|| team.iter().find(|c| c.matches(filter)))
            .map(|c| c.monster.id.clone());
        Self {
            data,
            game,
            request,
            offers,
            accepted,
            filter,
            team,
            selected,
            layout: Layout::new(),
        }
    }
    pub fn candidate(&self) -> Option<&Candidate<'_>> {
        self.team
            .iter()
            .find(|c| Some(&c.monster.id) == self.selected.as_ref())
    }
    pub fn count(&self, filter: Filter) -> usize {
        self.team.iter().filter(|c| c.matches(filter)).count()
    }
    fn offer_area(&self) -> Rect {
        let r = self.layout.left;
        Rect::new(r.x + 12., r.y + 70., r.w - 24., r.h - 82.)
    }
    fn offer_step(&self) -> f32 {
        if self.layout.area.h > 700. {
            122.
        } else {
            100.
        }
    }
    fn offer_count(&self) -> usize {
        self.offers.len() + self.game.resolved_contracts.len()
    }
    fn draw_offers(&self, s: &ContractDeskState) -> Option<UiAction> {
        let ui = &self.data.ui_text.contract_desk;
        let r = self.layout.left;
        panel(r, PAPER);
        let w = (r.w - 30.) / 2.;
        for (i, label) in [ui.available.as_str(), ui.accepted.as_str()]
            .iter()
            .enumerate()
        {
            let mut group = self
                .game
                .active_contracts
                .iter()
                .filter(|a| matches!(a.status, ContractStatus::Accepted) == (i == 1));
            let count = group.clone().count();
            let tab = Rect::new(r.x + 12. + i as f32 * (w + 6.), r.y + 12., w, 44.);
            if button(
                tab,
                &format!("{label} ({count})"),
                self.accepted == (i == 1),
            ) && self.accepted != (i == 1)
            {
                if let Some(first) = group.next() {
                    return Some(UiAction::SelectContractRequest(first.request_id.clone()));
                }
            }
        }
        list(
            self.offer_area(),
            &s.offers,
            self.offer_count(),
            1,
            self.offer_step(),
            |i, card| {
                let live = i < self.offers.len();
                let request = if live {
                    self.offers[i]
                } else {
                    &self.game.resolved_contracts[i - self.offers.len()]
                };
                let selected = self
                    .request
                    .is_some_and(|a| a.request_id == request.request_id);
                card_surface(card, selected, live);
                let name = self
                    .data
                    .contracts
                    .requests
                    .iter()
                    .find(|t| t.id == request.template_id)
                    .map_or(request.guest_name.as_str(), |t| &t.name);
                let x = card.x + 14.;
                line(
                    Rect::new(x, card.y + 9., card.w - 26., card.h - 42.),
                    name,
                    if card.w > 340. { 20. } else { 17. },
                    INK,
                );
                let y = card.bottom() - 35.;
                if live {
                    line(
                        Rect::new(x, y, card.w - 126., 32.),
                        &ui.due.replace("{day}", &request.deadline_day.to_string()),
                        16.,
                        SOFT,
                    );
                    line(
                        Rect::new(card.right() - 110., y, 106., 32.),
                        &ui.gold.replace("{value}", &request.reward.gold.to_string()),
                        17.,
                        LIGHT,
                    );
                } else {
                    line(
                        Rect::new(x, y, card.w - 26., 32.),
                        guest_status_label(self.data, &request.status),
                        16.,
                        SOFT,
                    );
                }
                (live && was_clicked_rect(card))
                    .then(|| UiAction::SelectContractRequest(request.request_id.clone()))
            },
        )
    }
}

pub(super) fn card_surface(r: Rect, selected: bool, live: bool) {
    panel(
        r,
        if selected {
            theme::PANEL_2
        } else if live && is_hovered_rect(r) {
            theme::BORDER_0
        } else if live {
            TILE
        } else {
            PAPER
        },
    );
    if selected {
        panel(Rect { w: 5., ..r }, color_u8!(194, 144, 247, 255));
    }
}

pub(crate) fn update_scroll(data: &GameData, game: &GameState, s: &mut ContractDeskState) {
    let b = Board::new(data, game, s);
    let l = &b.layout;
    if !l.narrow || s.view == View::Offers {
        s.offers.wheel_speed = b.offer_step();
        s.offers
            .update(b.offer_area(), b.offer_count() as f32 * b.offer_step());
    }
    if !l.narrow || s.view == View::Team {
        s.team.wheel_speed = team_step(l.right);
        s.team.update(
            team_area(l.right),
            b.count(b.filter) as f32 * team_step(l.right),
        );
    }
    if let Some(request) = b.request.filter(|_| !l.narrow || s.view == View::Terms) {
        let terms = Terms::new(&b, request);
        s.terms.update(terms.area, terms.height);
    }
}

pub fn draw_contract_desk(
    data: &GameData,
    s: &ContractDeskState,
    game: &GameState,
    error: Option<&str>,
) -> Option<UiAction> {
    let ui = &data.ui_text.contract_desk;
    clear_background(color_u8!(18, 16, 25, 255));
    let b = Board::new(data, game, s);
    let l = &b.layout;
    let r = l.area;
    line(
        Rect::new(r.x, 12., r.w - 142., 54.),
        &data.ui_text.contract_desk.title,
        if r.w < 500. { 17. } else { 27. },
        INK,
    );
    if r.w > 600. {
        line(
            Rect::new(r.right() - 340., 16., 185., 42.),
            &ui.gold.replace("{value}", &game.resources.gold.to_string()),
            19.,
            LIGHT,
        );
    }
    let mut action = draw_top_utility_bar(&data.ui_text.common.menu_button, UiAction::OpenMenu);
    action = action.or(draw_standard_gameplay_footer(
        data,
        r.x,
        screen_height() - 84.,
        r.w,
        Some(UiAction::OpenContractDesk),
    ));
    if l.narrow {
        let w = r.w / 3.;
        for (i, (label, view)) in [
            (ui.offers.as_str(), View::Offers),
            (ui.terms.as_str(), View::Terms),
            (ui.team.as_str(), View::Team),
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                Rect::new(r.x + i as f32 * w, 62., w - 4., 44.),
                label,
                s.view == view,
            ) {
                action = Some(UiAction::ContractView(view));
            }
        }
    }
    if !l.narrow || s.view == View::Offers {
        action = action.or(b.draw_offers(s));
    }
    if let Some(request) = b.request {
        if !l.narrow || s.view == View::Team {
            action = action.or(draw_team(&b, s));
        }
        if !l.narrow || s.view == View::Terms {
            let terms = Terms::new(&b, request);
            action = action.or(terms.draw(&b, request, s, error));
        }
    } else if !l.narrow || s.view != View::Offers || b.offer_count() == 0 {
        let c = l.center;
        line(
            Rect::new(c.x + 20., c.y + 86., c.w - 40., 180.),
            &data.ui_text.contract_desk.no_active_requests_message,
            20.,
            SOFT,
        );
    }
    action
}
