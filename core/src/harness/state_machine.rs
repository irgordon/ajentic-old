use crate::contracts::harness_state::{HarnessState, HarnessStateStatus};
use crate::contracts::planner_response::PlannerResponse;

pub fn apply_state_transition(harness_state: &mut HarnessState, planner_response: &PlannerResponse) {
    harness_state
        .recent_actions
        .push(planner_response.tool_outcome.name.clone());

    if !planner_response.next_step_metadata.step_label.trim().is_empty() {
        harness_state
            .recent_actions
            .push(planner_response.next_step_metadata.step_label.clone());
    }

    harness_state.status = match planner_response.policy_feedback.status_label.as_str() {
        "active" => HarnessStateStatus::Active,
        "paused" => HarnessStateStatus::Paused,
        "complete" => HarnessStateStatus::Complete,
        "blocked" => HarnessStateStatus::Blocked,
        _ => harness_state.status.clone(),
    };
}

pub fn increment_state_revision(harness_state: &mut HarnessState) {
    harness_state.state_revision += 1;
}
