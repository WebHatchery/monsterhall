use crate::data::GameData;
use crate::state::ContractState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ContractChainProgress {
    pub(super) step: u32,
    pub(super) total: u32,
    pub(super) next_name: Option<String>,
}

/// Derives a request's visible chain position from its runtime depth and the
/// catalogue's forward links. Standalone requests return `None`; the final
/// request remains identifiable because its non-zero depth survives the link.
pub(super) fn contract_chain_progress(
    data: &GameData,
    request: &ContractState,
) -> Option<ContractChainProgress> {
    let template = data
        .contracts
        .requests
        .iter()
        .find(|template| template.id == request.template_id)?;
    if request.chain_depth == 0 && template.follow_up_request_id.is_none() {
        return None;
    }

    let mut remaining = 0_u32;
    let mut next_id = template.follow_up_request_id.as_deref();
    let next_name = next_id.and_then(|id| {
        data.contracts
            .requests
            .iter()
            .find(|candidate| candidate.id == id)
            .map(|candidate| candidate.name.clone())
    });
    while let Some(id) = next_id {
        let Some(next) = data
            .contracts
            .requests
            .iter()
            .find(|candidate| candidate.id == id)
        else {
            break;
        };
        remaining = remaining.saturating_add(1);
        next_id = next.follow_up_request_id.as_deref();
    }

    let step = request.chain_depth.saturating_add(1);
    Some(ContractChainProgress {
        step,
        total: step.saturating_add(remaining),
        next_name,
    })
}

#[cfg(test)]
mod tests;
