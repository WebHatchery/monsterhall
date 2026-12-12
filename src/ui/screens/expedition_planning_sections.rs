//! Scroll input and clipped lists share geometry with the plan.
use super::expedition_planning_layout::*;
use crate::{
    data::{GameData, TowerFloorData},
    state::{
        CompanionJobState, CompanionState, ExpeditionPlanningState, ExpeditionView as View,
        GameState,
    },
    ui::actions::UiAction,
};
use macroquad::prelude::*;
use macroquad_toolkit::{
    input::is_hovered_rect,
    ui::{ScrollArea, VirtualUi},
};

fn floor_height(l: &Layout) -> f32 {
    let h = l.floors().h;
    h / (h / 56.).floor().max(1.)
}
pub(super) fn floors<'a>(data: &'a GameData, game: &GameState) -> Vec<&'a TowerFloorData> {
    data.floors
        .floors
        .iter()
        .filter(|f| game.town.unlocked_floor_ids.contains(&f.id))
        .collect()
}
pub(super) fn assigned(m: &CompanionState) -> bool {
    matches!(m.current_job, CompanionJobState::OnExpedition { .. })
}
pub(super) fn slot_height(l: &Layout) -> f32 {
    (l.slots().h / 3.).clamp(68., 162.)
}
pub(crate) fn update_scroll(
    data: &GameData,
    game: &GameState,
    state: &mut ExpeditionPlanningState,
) {
    let l = Layout::new();
    if state.view == View::Roster {
        let count = game.monsters.iter().filter(|m| !assigned(m)).count();
        state.roster.wheel_speed = 96.;
        state
            .roster
            .update(l.cards(), count.div_ceil(l.cols()) as f32 * l.row());
        return;
    }
    if !matches!(state.view, View::Destinations | View::Route | View::Party) {
        return;
    }
    if !l.narrow || state.view == View::Destinations {
        let list = floors(data, game);
        let view = l.floors();
        if state.reveal_selection {
            let y = list
                .iter()
                .position(|f| f.id == state.selected_floor_id)
                .unwrap_or_default() as f32
                * floor_height(&l);
            let current = state.destinations.offset();
            if y < current || y + floor_height(&l) > current + view.h {
                state.destinations.set_offset((y - view.h * 0.5).max(0.));
            }
            state.reveal_selection = false;
        }
        state.destinations.wheel_speed = floor_height(&l);
        state
            .destinations
            .update(view, list.len() as f32 * floor_height(&l));
    }
    if !l.narrow || state.view == View::Party {
        state
            .party
            .update(l.slots(), f32::from(game.town.party_size) * slot_height(&l));
    }
}

pub(super) fn list(
    view: Rect,
    scroll: &ScrollArea,
    count: usize,
    cols: usize,
    step: f32,
    mut draw: impl FnMut(usize, Rect) -> Option<UiAction>,
) -> Option<UiAction> {
    let height = count.div_ceil(cols) as f32 * step;
    let gap = if height > view.h { 16. } else { 0. };
    let width = (view.w - gap) / cols as f32;
    let mut action = None;
    VirtualUi::new(screen_width(), screen_height()).with_clip(view, || {
        for i in 0..count {
            let y = view.y + (i / cols) as f32 * step - scroll.offset();
            if y + step < view.y || y >= view.bottom() {
                continue;
            }
            let r = Rect::new(view.x + (i % cols) as f32 * width, y, width, step - 6.);
            if let Some(a) = draw(i, r) {
                action = Some(a);
            }
        }
    });
    scroll.draw_scrollbar(view, height);
    if is_hovered_rect(view) && !scroll.absorbs_press() {
        action
    } else {
        None
    }
}

pub(super) fn destinations(
    data: &GameData,
    state: &ExpeditionPlanningState,
    game: &GameState,
    l: &Layout,
) -> Option<UiAction> {
    let r = l.left;
    panel(r, PAPER);
    line(
        Rect::new(r.x + 20., r.y + 11., r.w - 32., 38.),
        &data.ui_text.expedition_planning.destinations,
        20.,
        INK,
    );
    let floors = floors(data, game);
    let art_y = l.floors().y + floor_height(l) * floors.len() as f32 + 12.;
    if r.bottom() - art_y > 160. {
        use crate::ui::art_helpers::{draw_cover_texture, with_ui_textures};
        with_ui_textures(|textures| {
            draw_cover_texture(
                &textures.expedition_feature,
                r.x,
                art_y,
                r.w,
                r.bottom() - art_y,
                WHITE,
            )
        });
    }
    list(
        l.floors(),
        &state.destinations,
        floors.len(),
        1,
        floor_height(l),
        |i, r| {
            let f = floors[i];
            choice(r, &f.name, state.selected_floor_id == f.id)
                .then(|| UiAction::SelectExpeditionFloor(f.id.clone()))
        },
    )
}
