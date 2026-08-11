use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RealizedExpeditionRewards {
    pub(super) materials: u32,
    pub(super) arcane_residue: u32,
    pub(super) eggs: u32,
    pub(super) relics: u32,
}

pub(super) fn realized_expedition_rewards(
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

pub(super) fn expedition_condition_cost_pct(data: &GameData, priority: &ExpeditionPriority) -> u32 {
    if matches!(priority, ExpeditionPriority::RecoveryFocused) {
        data.config.day_cycle.recovery_focused_condition_cost_pct
    } else {
        100
    }
}

#[cfg(test)]
mod tests;
