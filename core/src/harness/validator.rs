use std::collections::BTreeMap;

use crate::contracts::harness_state::HarnessState;
use crate::contracts::planner_request::PlannerRequest;
use crate::contracts::planner_response::PlannerResponse;
use crate::harness::HarnessResult;

pub fn validate_planner_request(state: &HarnessState, planner_request: &PlannerRequest) -> HarnessResult<()> {
    let mut required_fields: BTreeMap<&str, &str> = BTreeMap::new();
    required_fields.insert("task_id", planner_request.task_id.as_str());
    required_fields.insert("planner_id", planner_request.planner_id.as_str());
    required_fields.insert("rationale_summary", planner_request.rationale_summary.as_str());
    required_fields.insert("expected_outcome", planner_request.expected_outcome.as_str());
    required_fields.insert("tool_call.name", planner_request.tool_call.name.as_str());

    if let Some(fallback) = &planner_request.fallback {
        required_fields.insert("fallback.name", fallback.name.as_str());
    }

    for (field, value) in required_fields {
        if value.trim().is_empty() {
            return Err(format!("planner_request field '{field}' must be non-empty"));
        }
    }

    if planner_request.task_id != state.task_id {
        return Err("planner_request.task_id must match harness_state.task_id".to_string());
    }

    if planner_request.state_revision != state.state_revision {
        return Err("planner_request.state_revision must match harness_state.state_revision".to_string());
    }

    let serialized = serde_json::to_value(planner_request)
        .map_err(|err| format!("planner_request serialization failed: {err}"))?;
    serde_json::from_value::<PlannerRequest>(serialized)
        .map_err(|err| format!("planner_request contract validation failed: {err}"))?;

    Ok(())
}

pub fn verify_contract_conformance(
    planner_request: &PlannerRequest,
    planner_response: &PlannerResponse,
) -> HarnessResult<()> {
    let serialized = serde_json::to_value(planner_response)
        .map_err(|err| format!("planner_response serialization failed: {err}"))?;
    serde_json::from_value::<PlannerResponse>(serialized)
        .map_err(|err| format!("planner_response contract validation failed: {err}"))?;

    if !planner_response.accepted {
        return Err("planner_response.accepted must be true for state transition".to_string());
    }

    if planner_response.state_revision != planner_request.state_revision {
        return Err("planner_response.state_revision must match planner_request.state_revision".to_string());
    }

    Ok(())
}
