//! Flow the patron brief and comparison independently of the fixed actions.
use super::{
    contract_candidate::requirements, contract_chain::contract_chain_progress,
    contract_desk::Board, expedition_planning_layout::*,
};
use crate::{
    engine::{self, ContractServiceOutcome as Outcome},
    state::{ContractDeskState, ContractState, ContractView},
    ui::{
        actions::UiAction,
        art_assets::draw_patron_art,
        core::{draw_body_text, scaled_font_size},
        theme,
        view_models::{format_resources_state, monster_name_by_id, room_name_by_id},
    },
};
use macroquad::prelude::*;
use macroquad_toolkit::ui::{wrap_text, VirtualUi};

struct Label {
    x: f32,
    y: f32,
    size: f32,
    color: Color,
    text: String,
}

pub(super) struct Terms {
    pub area: Rect,
    pub height: f32,
    portrait: f32,
    labels: Vec<Label>,
    stripes: Vec<Rect>,
    warning: String,
}
impl Terms {
    fn text(&mut self, x: f32, y: f32, w: f32, text: &str, size: f32, color: Color) -> f32 {
        let font = scaled_font_size(size);
        let mut top = y;
        for line in wrap_text(text, w, font) {
            self.labels.push(Label {
                x,
                y: top + font,
                size,
                color,
                text: line,
            });
            top += font + 4.;
        }
        top
    }

    pub fn new(b: &Board, r: &ContractState) -> Self {
        let ui = &b.data.ui_text.contract_desk;
        let c = b.layout.center;
        let large = c.h > 700. && c.w > 600.;
        let pad = if large { 26. } else { 14. };
        let area = Rect::new(c.x + pad, c.y + pad, c.w - 2. * pad, c.h - pad - 122.);
        let w = area.w - 16.;
        let portrait = (w * 0.28).min(if large { 190. } else { 90. });
        let mut t = Self {
            area,
            height: 0.,
            portrait,
            labels: vec![],
            stripes: vec![],
            warning: String::new(),
        };
        let data = b.data;
        let template = data
            .contracts
            .requests
            .iter()
            .find(|item| item.id == r.template_id);
        let title = template.map_or(&r.guest_name, |item| &item.name);
        let patron = data
            .patron_archetypes
            .archetypes
            .iter()
            .find(|p| p.id == r.archetype_id)
            .map_or(&r.guest_name, |p| &p.name);
        let x = portrait + 16.;
        let body = if large { 18. } else { 16. };
        let gap = if large { 24. } else { 6. };
        let mut y = t.text(
            x,
            if large { 18. } else { 0. },
            w - x,
            title,
            if large { 26. } else { 21. },
            INK,
        );
        y = t.text(
            x,
            y + 4.,
            w - x,
            &format!(
                "{patron}  /  {}",
                room_name_by_id(data, &r.requested_room_id)
            ),
            body,
            SOFT,
        );
        if let Some(chain) = contract_chain_progress(data, r) {
            let next = chain.next_name.map_or_else(
                || ui.final_step.clone(),
                |name| ui.next.replace("{name}", &name),
            );
            y = t.text(
                x,
                y + 6.,
                w - x,
                &ui.step
                    .replace("{step}", &chain.step.to_string())
                    .replace("{total}", &chain.total.to_string())
                    .replace("{next}", &next),
                body - 1.,
                color_u8!(206, 174, 255, 255),
            );
        }
        y = y.max(portrait) + gap;
        if let Some(item) = template {
            y = t.text(0., y, w, &item.description, body, SOFT) + gap;
        }
        let split = w * 0.56;
        let reward = t.text(
            0.,
            y,
            split - 8.,
            &format_resources_state(data, &r.reward),
            body + 2.,
            LIGHT,
        );
        let due = t.text(
            split,
            y,
            w - split,
            &ui.due.replace("{day}", &r.deadline_day.to_string()),
            body + 2.,
            INK,
        );
        let penalty = t.text(
            split,
            due,
            w - split,
            &ui.penalty.replace("{value}", &r.penalty_gold.to_string()),
            body - 1.,
            ALERT,
        );
        y = reward.max(penalty) + gap;
        let prep = engine::hall_preparation_quality(data, b.game);
        if prep < r.preparation_quality_required {
            t.warning = ui
                .preparation
                .replace("{current}", &prep.to_string())
                .replace("{required}", &r.preparation_quality_required.to_string());
        }
        let candidate = b.candidate();
        let m = candidate.map(|c| c.monster);
        let checks = requirements(data, b.game, r, m);
        let name = m.map_or(ui.choose.as_str(), |m| m.name.as_str());
        let summary = if m.is_some() {
            ui.match_count
                .replace("{name}", name)
                .replace(
                    "{met}",
                    &checks.iter().filter(|r| r.met).count().to_string(),
                )
                .replace("{total}", &checks.len().to_string())
        } else {
            name.to_owned()
        };
        y = t.text(0., y, w, &summary, body + 2., INK) + gap * 0.5;
        let need = w * 0.54;
        let actual = w * 0.79;
        let mut row = |y: f32, label: &str, a: &str, b: &str, color: Color, stripe: bool| {
            let bottom = t
                .text(8., y, need - 12., label, body, SOFT)
                .max(t.text(need, y, actual - need - 4., a, body, INK))
                .max(t.text(actual, y, w - actual, b, body, color))
                + if large { 14. } else { 3. };
            if stripe {
                t.stripes.push(Rect::new(0., y, w, bottom - y));
            }
            bottom
        };
        y = row(
            y,
            ui.requirement.as_str(),
            ui.needed.as_str(),
            ui.actual.as_str(),
            SOFT,
            false,
        );
        for (i, check) in checks.iter().enumerate() {
            let color = if m.is_none() {
                SOFT
            } else if check.met {
                GOOD
            } else {
                ALERT
            };
            y = row(
                y,
                &check.label,
                &check.need,
                &check.actual,
                color,
                i % 2 == 0,
            );
        }
        if let Some(c) = candidate {
            if !c.note.is_empty() && !c.assigned && c.outcome != Outcome::Refused {
                y = t.text(0., y + gap, w, &c.note, body, LIGHT);
            }
            let pct =
                engine::day_cycle::companion_effectiveness_pct(&data.config.day_cycle, c.monster);
            if pct < 100 && c.outcome != Outcome::Refused {
                y = t.text(
                    0.,
                    y + gap,
                    w,
                    &ui.condition.replace("{pct}", &pct.to_string()),
                    body,
                    LIGHT,
                );
            }
        }
        t.height = y + 2.;
        t
    }

    pub fn draw(
        &self,
        b: &Board,
        r: &ContractState,
        s: &ContractDeskState,
        error: Option<&str>,
    ) -> Option<UiAction> {
        let ui = &b.data.ui_text.contract_desk;
        let c = b.layout.center;
        panel(c, PAPER);
        let x = self.area.x;
        let y = self.area.y - s.terms.offset();
        VirtualUi::new(screen_width(), screen_height()).with_clip(self.area, || {
            draw_patron_art(&r.archetype_id, x, y, self.portrait, self.portrait);
            for stripe in &self.stripes {
                panel(
                    Rect {
                        x,
                        y: y + stripe.y,
                        ..*stripe
                    },
                    TILE,
                );
            }
            for label in &self.labels {
                draw_body_text(
                    &label.text,
                    x + label.x,
                    y + label.y,
                    label.size,
                    label.color,
                );
            }
        });
        s.terms.draw_scrollbar(self.area, self.height);
        let width = self.area.w;
        let bottom = c.bottom();
        panel(Rect::new(x, bottom - 120., width, 1.), theme::BORDER_0);
        let candidate = b.candidate();
        let assigned = r.assigned_monster_id.as_ref();
        let partial = candidate.is_some_and(|m| m.outcome == Outcome::Partial);
        let status = if let Some(msg) = error {
            msg.to_owned()
        } else if !self.warning.is_empty() {
            self.warning.clone()
        } else if let Some(id) = assigned {
            ui.assigned
                .replace("{name}", &monster_name_by_id(b.game, id))
        } else if let Some(m) = candidate {
            match m.outcome {
                Outcome::Refused => {
                    if m.note.is_empty() {
                        ui.unmet.clone()
                    } else {
                        m.note.clone()
                    }
                }
                Outcome::Partial => ui.partial.replace("{name}", &m.monster.name),
                Outcome::Full => ui.ready.replace("{name}", &m.monster.name),
            }
        } else {
            ui.choose.clone()
        };
        line(
            Rect::new(x, bottom - 114., width, 54.),
            &status,
            16.,
            if error.is_some() {
                ALERT
            } else if partial || !self.warning.is_empty() {
                LIGHT
            } else {
                SOFT
            },
        );
        let clear = assigned.is_some();
        let left = width * 0.32;
        let y = bottom - 60.;
        if button(
            Rect::new(x, y, left, 46.),
            ui.decline_contract_button.as_str(),
            false,
        ) {
            return Some(UiAction::DeclineContract(r.request_id.clone()));
        }
        let mut start = x + left + 6.;
        if clear {
            if button(
                Rect::new(start, y, left, 46.),
                ui.clear_assignment_button.as_str(),
                false,
            ) {
                return Some(UiAction::ClearGuestAssignment(r.request_id.clone()));
            }
            start += left + 6.;
        }
        let primary = Rect::new(start, y, x + width - start, 46.);
        if let Some(m) = candidate.filter(|m| !m.assigned && m.outcome != Outcome::Refused) {
            let label = if partial || !self.warning.is_empty() {
                ui.assign_half.as_str()
            } else if clear {
                ui.reassign.as_str()
            } else {
                ui.accept.as_str()
            };
            if button(primary, label, true) {
                return Some(UiAction::AssignMonsterToGuest(
                    r.request_id.clone(),
                    m.monster.id.clone(),
                ));
            }
        } else if b.layout.narrow && button(primary, ui.team.as_str(), true) {
            return Some(UiAction::ContractView(ContractView::Team));
        }
        None
    }
}
