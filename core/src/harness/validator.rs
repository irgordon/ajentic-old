use crate::contracts::harness_state::HarnessState;
use crate::contracts::planner_request::PlannerRequest;
use crate::contracts::planner_response::PlannerResponse;

pub fn validate_planner_request(
    planner_request: &PlannerRequest,
    harness_state: &HarnessState,
) -> Result<(), String> {
    if planner_request.task_id != harness_state.task_id {
        return Err(String::from("planner_request.task_id does not match harness_state.task_id"));
    }

    if planner_request.state_revision != harness_state.state_revision {
        return Err(String::from(
            "planner_request.state_revision does not match harness_state.state_revision",
        ));
    }

    Ok(())
}

pub fn validate_planner_request_json(raw: &serde_json::Value) -> Result<PlannerRequest, String> {
    serde_json::from_value(raw.clone())
        .map_err(|err| format!("planner_request contract validation failed: {}", err))
}

pub fn verify_contract_conformance(
    planner_request: &PlannerRequest,
    planner_response: &PlannerResponse,
    harness_state: &HarnessState,
) -> Result<(), String> {
    serde_json::to_value(planner_request)
        .and_then(serde_json::from_value::<PlannerRequest>)
        .map_err(|err| format!("planner_request type validation failed: {}", err))?;

    serde_json::to_value(planner_response)
        .and_then(serde_json::from_value::<PlannerResponse>)
        .map_err(|err| format!("planner_response type validation failed: {}", err))?;

    serde_json::to_value(harness_state)
        .and_then(serde_json::from_value::<HarnessState>)
        .map_err(|err| format!("harness_state type validation failed: {}", err))?;

    if planner_response.state_revision != harness_state.state_revision {
        return Err(String::from(
            "planner_response.state_revision does not match harness_state.state_revision",
        ));
    }

    if planner_response.state_revision != planner_request.state_revision {
        return Err(String::from(
            "planner_response.state_revision does not match planner_request.state_revision",
        ));
    }

    Ok(())
}
