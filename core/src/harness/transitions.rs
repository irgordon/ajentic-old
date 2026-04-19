use crate::contracts::harness_state::HarnessState;
use crate::contracts::planner_response::PlannerResponse;

pub fn apply_planner_response(
    harness_state: &mut HarnessState,
    planner_response: &PlannerResponse,
) -> Result<(), String> {
    harness_state
        .recent_actions
        .push(planner_response.tool_outcome.name.clone());
    harness_state
        .recent_actions
        .push(planner_response.next_step_metadata.step_label.clone());
    Ok(())
}

pub fn increment_state_revision(harness_state: &mut HarnessState) {
    harness_state.state_revision += 1;
}
