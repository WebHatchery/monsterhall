//! Internal expedition outcomes module.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealizedExpeditionRewards {
    pub materials: u32,
    pub arcane_residue: u32,
    pub eggs: u32,
    pub relics: u32,
}

pub fn realized_expedition_rewards(
    data: &GameData,
    preview: &ExpeditionPlanPreview,
    succeeded: bool,
) -> RealizedExpeditionRewards {
    let salvage_pct = if succeeded {
        100
    } else {
        data.config.day_cycle.expedition_failure_salvage_pct
    };
    RealizedExpeditionRewards {
        materials: scale_by_effectiveness(preview.projected_materials, salvage_pct),
        arcane_residue: scale_by_effectiveness(preview.projected_arcane_residue, salvage_pct),
        eggs: if succeeded { preview.projected_eggs } else { 0 },
        relics: if succeeded {
            preview.projected_relics
        } else {
            0
        },
    }
}

pub fn expedition_condition_cost_pct(data: &GameData, priority: &ExpeditionPriority) -> u32 {
    if matches!(priority, ExpeditionPriority::RecoveryFocused) {
        data.config.day_cycle.recovery_focused_condition_cost_pct
    } else {
        100
    }
}
