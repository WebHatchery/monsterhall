//! Internal contract detail layout module.

/// Responsive geometry for the selected-contract metadata block.
///
/// The 1920px layout has room for generous requirement badges. At 1280px the
/// detail panel is only 922px wide, so those same offsets paint directly over
/// rewards and action buttons. Keeping the alternate geometry together makes
/// every row switch at the same breakpoint.
#[derive(Debug, Clone, Copy)]
pub struct ContractDetailResponsiveLayout {
    pub compact: bool,
    pub metric_offset: f32,
    pub chain_width: f32,
    pub requirement_offset: f32,
    pub requirement_y: f32,
    pub species_width: f32,
    pub skill_width: f32,
    pub quality_width: f32,
    pub badge_gap: f32,
    pub history_y: f32,
    pub history_width: f32,
    pub assigned_offset: f32,
    pub assigned_y: f32,
    pub assigned_width: f32,
    pub actions_y: f32,
    pub error_y: f32,
}

impl ContractDetailResponsiveLayout {
    pub fn new(detail_width: f32) -> Self {
        let compact = detail_width < 1_050.0;
        Self {
            compact,
            metric_offset: if compact { 360.0 } else { 508.0 },
            chain_width: if compact { 210.0 } else { 430.0 },
            requirement_offset: 500.0,
            requirement_y: if compact { 232.0 } else { 214.0 },
            species_width: if compact { 104.0 } else { 148.0 },
            skill_width: if compact { 142.0 } else { 180.0 },
            quality_width: if compact { 96.0 } else { 116.0 },
            badge_gap: 8.0,
            history_y: if compact { 262.0 } else { 244.0 },
            history_width: if compact { 358.0 } else { 336.0 },
            assigned_offset: if compact { 150.0 } else { 500.0 },
            assigned_y: if compact { 294.0 } else { 282.0 },
            assigned_width: if compact { 300.0 } else { 336.0 },
            actions_y: if compact { 294.0 } else { 282.0 },
            error_y: if compact { 322.0 } else { 314.0 },
        }
    }

    pub fn skill_offset(self) -> f32 {
        self.species_width + self.badge_gap
    }

    pub fn quality_offset(self) -> f32 {
        self.skill_offset() + self.skill_width + self.badge_gap
    }
}
