//! Party slots and the roster use the same party projection as day resolution.
use super::{
    expedition_planning_layout::*,
    expedition_planning_sections::{assigned, list, slot_height},
    expedition_planning_view::{resources, Plan},
    expedition_roster::expedition_species_label,
};
use crate::{
    engine::{self, ExpeditionPlanPreview},
    state::{CompanionJobState, CompanionState, ExpeditionView as View},
    ui::{
        actions::UiAction,
        art::{draw_species_portrait, UiIcon},
        theme,
        view_models::{
            fill_template, monster_depth_role_label, species_name_by_id, trait_names_for_monster,
        },
    },
};
use macroquad::prelude::*;
use macroquad_toolkit::input::was_clicked_rect;

fn members<'a>(p: &Plan<'a>) -> Vec<&'a CompanionState> {
    p.game.monsters.iter().filter(|m| assigned(m)).collect()
}

pub(super) fn party(p: &Plan, l: &Layout) -> Option<UiAction> {
    let r = l.right;
    panel(r, PAPER);
    let t = &p.data.ui_text.expedition_planning;
    let x = r.x + 16.;
    let w = r.w - 32.;
    line(Rect::new(x, r.y + 10., w, 38.), &t.party_title, 20., INK);
    let party = members(p);
    let slots = l.slots();
    let action = list(
        slots,
        &p.state.party,
        usize::from(p.game.town.party_size),
        1,
        slot_height(l),
        |i, b| {
            if let Some(m) = party.get(i) {
                panel(b, TILE);
                let pw = (b.h * 0.88).min(128.);
                draw_species_portrait(p.data, m, b.x, b.y, pw, b.h);
                let left = b.x + pw + 6.;
                let y = b.y + (b.h - 58.) * 0.5;
                line(Rect::new(left, y, b.w - pw - 64., 30.), &m.name, 18., INK);
                line(
                    Rect::new(left, y + 30., b.w - pw - 56., 29.),
                    &species_name_by_id(p.data, &m.species_id),
                    15.,
                    SOFT,
                );
                let close = Rect::new(b.right() - 48., b.y + (b.h - 46.) * 0.5, 46., 46.);
                if button(close, "×", false) {
                    return Some(UiAction::AssignMonsterToIdle(m.id.clone()));
                }
                if was_clicked_rect(b) {
                    return Some(UiAction::ExpeditionView(View::Companion(m.id.clone())));
                }
            } else if button(
                b,
                if i == party.len() {
                    &t.add_monster
                } else {
                    "+"
                },
                false,
            ) {
                return Some(UiAction::ExpeditionView(View::Roster));
            }
            None
        },
    );
    let mut y = slots.bottom() + 10.;
    let high = r.h > 700.;
    let row = |y, h| Rect::new(x, y, w, h);
    let Ok(preview) = &p.forecast else {
        line(row(y, 88.), &t.no_preview_message, 17., ALERT);
        return action;
    };
    if party.is_empty() {
        line(row(y + 15., 66.), &t.risk_no_party_label, 18., SOFT);
    } else {
        let pct = preview.success_chance_pct;
        let color = risk_color(preview.injury_risk_score);
        line(row(y, 40.), &t.success_chance_label, 18., INK);
        line(
            Rect::new(x + w - 82., y - 4., 88., 42.),
            &format!("{pct}%"),
            22.,
            INK,
        );
        meter(row(y + 40., 7.), pct, color);
        line(
            row(y + 53., 36.),
            risk_label(&p.data.ui_text, preview.injury_risk_score),
            18.,
            color,
        );
        if preview.party_effectiveness_pct < 100 {
            line(
                row(y + 86., 30.),
                &format!(
                    "{} {}%",
                    t.party_condition_label, preview.party_effectiveness_pct
                ),
                15.,
                LIGHT,
            );
        }
    }
    y += if high { 144. } else { 114. };
    cost(p, row(y, 72.));
    if !party.is_empty() {
        if high {
            line(row(r.bottom() - 102., 30.), &t.depart_hint, 15., SOFT);
        }
        if button(row(r.bottom() - 64., 50.), &t.depart, true) {
            return Some(UiAction::ResolveDay);
        }
    }
    action
}

fn cost(p: &Plan, r: Rect) {
    let t = &p.data.ui_text.expedition_planning;
    let c = engine::expedition_prep_cost(p.floor, p.mission);
    let a = &p.game.resources;
    let items = [
        (UiIcon::ResourceGold, c.gold, c.gold > a.gold),
        (
            UiIcon::ResourceMaterials,
            c.tower_materials,
            c.tower_materials > a.tower_materials,
        ),
        (
            UiIcon::ResourceResidue,
            c.arcane_residue,
            c.arcane_residue > a.arcane_residue,
        ),
        (UiIcon::ResourceRelic, c.relics, c.relics > a.relics),
        (UiIcon::ResourceEgg, c.eggs, c.eggs > a.eggs),
    ];
    let short = items[..3].iter().any(|i| i.2);
    let title = if items.iter().all(|i| i.1 == 0) {
        &t.costless
    } else if short {
        &t.shortage_warning
    } else {
        &t.preparation
    };
    line(
        Rect { h: 32., ..r },
        title,
        16.,
        if short { ALERT } else { SOFT },
    );
    resources(Rect { y: r.y + 34., ..r }, &items);
}

pub(super) fn roster(p: &Plan, l: &Layout) -> Option<UiAction> {
    let r = l.area;
    panel(r, PAPER);
    let t = &p.data.ui_text.expedition_planning;
    let c = &p.data.ui_text.common;
    line(
        Rect::new(r.x + 18., r.y + 12., r.w - 154., 48.),
        &t.pick_member,
        21.,
        INK,
    );
    if choice(
        Rect::new(r.right() - 134., r.y + 10., 120., 46.),
        &c.close_button,
        false,
    ) {
        return Some(UiAction::ExpeditionView(View::Party));
    }
    let mut available = p
        .game
        .monsters
        .iter()
        .filter(|m| !assigned(m))
        .collect::<Vec<_>>();
    available.sort_by_key(|m| {
        (
            engine::is_booked_for_contract(p.game, &m.id),
            coverage(p, m).is_empty(),
        )
    });
    if available.is_empty() {
        line(l.cards(), &t.team_empty_message, 18., SOFT);
    }
    list(
        l.cards(),
        &p.state.roster,
        available.len(),
        l.cols(),
        l.row(),
        |i, b| {
            let m = available[i];
            card(
                p,
                m,
                Rect {
                    x: b.x + 5.,
                    w: b.w - 10.,
                    ..b
                },
            )
        },
    )
}

fn coverage(p: &Plan, m: &CompanionState) -> Vec<String> {
    let mut labels = engine::monster_hazard_counter_labels(p.data, p.floor, m);
    if let Ok(current) = &p.forecast {
        labels.retain(|label| {
            current
                .hazard_countermeasures
                .iter()
                .any(|h| !h.matched && h.label == *label)
        });
    }
    labels
}

fn projection(p: &Plan, m: &CompanionState) -> Option<ExpeditionPlanPreview> {
    let mut party = members(p);
    if p.forecast.is_err()
        || assigned(m)
        || engine::is_booked_for_contract(p.game, &m.id)
        || party.len() >= usize::from(p.game.town.party_size)
    {
        return None;
    }
    party.push(m);
    Some(engine::day_cycle::previews::calculate_expedition_plan(
        p.data,
        p.game,
        p.floor,
        p.mission,
        &p.state.priority,
        &party,
    ))
}

fn condition(p: &Plan, m: &CompanionState) -> String {
    let t = &p.data.ui_text.expedition_planning;
    let mut labels = Vec::new();
    if m.injury > 0 {
        labels.push(t.injured.as_str());
    }
    if m.corruption > 0 {
        let ready = p.data.mutations.mutations.iter().any(|rule| {
            rule.source_species_id == m.species_id
                && m.corruption >= rule.minimum_corruption
                && rule
                    .required_trait_ids
                    .iter()
                    .all(|id| m.trait_ids.contains(id))
        });
        labels.push(if ready {
            &t.mutation_ready
        } else {
            &t.unstable
        });
    }
    if labels.is_empty() {
        return t.uninjured.clone();
    }
    labels.join(" · ")
}

fn tradeoff<'a>(p: &Plan<'a>, m: &CompanionState) -> &'a str {
    let t = &p.data.ui_text.expedition_planning;
    if engine::is_booked_for_contract(p.game, &m.id) {
        return &p.data.ui_text.common.assignment_booked_label;
    }
    match m.current_job {
        CompanionJobState::GuildJob { .. } => &t.leave_job,
        CompanionJobState::Resting => &t.leave_rest,
        CompanionJobState::Idle => &t.ready_label,
        CompanionJobState::OnExpedition { .. } => &t.party_title,
    }
}

fn stars(p: &Plan, m: &CompanionState, x: f32, y: f32) {
    for i in 0..engine::max_quality_rank(&p.data.config.day_cycle) {
        let center = vec2(x + f32::from(i) * 20., y);
        let color = if i < m.quality_rank {
            LIGHT
        } else {
            theme::BORDER_1
        };
        let point = |k: i32| {
            center
                + Vec2::from_angle((k as f32 * 0.2 - 0.5) * std::f32::consts::PI)
                    * if k % 2 == 0 { 9. } else { 4. }
        };
        for k in 0..10 {
            draw_triangle(center, point(k), point(k + 1), color);
        }
    }
}

fn card(p: &Plan, m: &CompanionState, b: Rect) -> Option<UiAction> {
    let t = &p.data.ui_text.expedition_planning;
    panel(b, TILE);
    let x = b.x + 12.;
    let w = b.w - 24.;
    let y = b.bottom() - 294.;
    let row = |dy, h| Rect::new(x, y + dy, w, h);
    draw_species_portrait(p.data, m, b.x, b.y, b.w, y - b.y);
    line(row(1., 32.), &m.name, 19., INK);
    line(
        row(31., 28.),
        &species_name_by_id(p.data, &m.species_id),
        16.,
        SOFT,
    );
    stars(p, m, x + 9., y + 73.);
    let pct = engine::companion_effectiveness(p.data, m);
    line(
        row(87., 30.),
        &format!("{}   {}%", t.condition_label, pct),
        15.,
        SOFT,
    );
    meter(row(115., 5.), pct, if pct == 100 { GOOD } else { LIGHT });
    line(
        row(123., 29.),
        &condition(p, m),
        15.,
        if m.injury > 0 || m.corruption > 0 {
            LIGHT
        } else {
            GOOD
        },
    );
    line(row(151., 29.), tradeoff(p, m), 15., SOFT);
    let projected = projection(p, m);
    if let Some(next) = projected.as_ref() {
        let covers = coverage(p, m);
        if let Some(label) = covers.first() {
            line(
                row(179., 31.),
                &fill_template(&t.covers, &[("{hazard}", label.clone())]),
                15.,
                GOOD,
            );
        } else {
            line(
                row(179., 31.),
                risk_label(&p.data.ui_text, next.injury_risk_score),
                15.,
                risk_color(next.injury_risk_score),
            );
        }
        line(row(208., 30.), &chance(p, next), 16., INK);
        if button(row(240., 46.), &p.data.ui_text.common.assign_button, true) {
            return Some(UiAction::AssignMonsterToExpedition(
                m.id.clone(),
                p.floor.id.clone(),
            ));
        }
    } else {
        button(row(240., 46.), &t.review_label, false);
    }
    was_clicked_rect(b).then(|| UiAction::ExpeditionView(View::Companion(m.id.clone())))
}

fn chance(p: &Plan, next: &ExpeditionPlanPreview) -> String {
    let t = &p.data.ui_text.expedition_planning;
    let pct = next.success_chance_pct;
    if let Ok(current) = &p.forecast {
        if current.injury_risk_score.is_some() && current.success_chance_pct != pct {
            return fill_template(
                &t.odds_change,
                &[
                    ("{before}", current.success_chance_pct.to_string()),
                    ("{after}", pct.to_string()),
                ],
            );
        }
    }
    format!("{}   {}%", t.success_chance_label, pct)
}

pub(super) fn companion(p: &Plan, l: &Layout, id: &str) -> Option<UiAction> {
    let m = p.game.monsters.iter().find(|m| m.id == id)?;
    let t = &p.data.ui_text.expedition_planning;
    let r = l.area;
    panel(r, PAPER);
    let pw = if r.w > 840. {
        (r.h * 0.85).min(r.w * 0.43)
    } else {
        0.
    };
    if pw > 0. {
        draw_species_portrait(p.data, m, r.x + 10., r.y + 10., pw, r.h - 20.);
    }
    let x = r.x + pw + 22.;
    let w = r.right() - x - 20.;
    let row = |dy, h| Rect::new(x, r.y + dy, w, h);
    line(row(14., 48.), &m.name, 24., INK);
    line(
        row(68., 70.),
        &expedition_species_label(p.data, p.floor, m),
        17.,
        LIGHT,
    );
    line(
        row(142., 52.),
        &format!(
            "{}   ·   {}",
            monster_depth_role_label(p.data, m),
            trait_names_for_monster(p.data, m)
        ),
        16.,
        SOFT,
    );
    let stats = engine::effective_stats(p.data, m);
    let labels = &p.data.ui_text.monster_profile;
    line(
        row(200., 52.),
        &format!(
            "{} {}    {} {}    {} {}",
            labels.power_label,
            stats.power,
            labels.endurance_label,
            stats.endurance,
            labels.instinct_label,
            stats.instinct
        ),
        16.,
        INK,
    );
    line(
        row(256., 50.),
        &format!(
            "{} {}%   ·   {}",
            t.condition_label,
            engine::companion_effectiveness(p.data, m),
            condition(p, m)
        ),
        16.,
        SOFT,
    );
    line(row(311., 36.), tradeoff(p, m), 18., LIGHT);
    let projected = projection(p, m);
    if let Some(next) = &projected {
        line(row(358., 40.), &chance(p, next), 19., INK);
        line(
            row(401., 44.),
            risk_label(&p.data.ui_text, next.injury_risk_score),
            18.,
            risk_color(next.injury_risk_score),
        );
    }
    let back = if assigned(m) {
        View::Party
    } else {
        View::Roster
    };
    if choice(
        Rect::new(x, r.bottom() - 64., w * 0.45, 50.),
        &p.data.ui_text.common.close_button,
        false,
    ) {
        return Some(UiAction::ExpeditionView(back));
    }
    let b = Rect::new(x + w * 0.5, r.bottom() - 64., w * 0.5, 50.);
    if assigned(m) && choice(b, &t.remove_member, false) {
        return Some(UiAction::AssignMonsterToIdle(m.id.clone()));
    }
    if projected.is_some() && choice(b, &p.data.ui_text.common.assign_button, true) {
        return Some(UiAction::AssignMonsterToExpedition(
            m.id.clone(),
            p.floor.id.clone(),
        ));
    }
    None
}
