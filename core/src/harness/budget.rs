use crate::contracts::harness_state::HarnessState;
use crate::contracts::planner_request::{Intent, PlannerRequest};
use crate::harness::HarnessResult;

pub fn apply_budget_updates(harness_state: &mut HarnessState, planner_request: &PlannerRequest) -> HarnessResult<()> {
    match planner_request.intent {
        Intent::Edit => decrement_counter(
            &mut harness_state.budgets.remaining_edit_attempts,
            "remaining_edit_attempts",
        ),
        Intent::Verify => decrement_counter(
            &mut harness_state.budgets.remaining_verify_attempts,
            "remaining_verify_attempts",
        ),
        Intent::Escalate => decrement_counter(
            &mut harness_state.budgets.remaining_escalations,
            "remaining_escalations",
        ),
        Intent::Search | Intent::Read | Intent::Summarize | Intent::Stop => Ok(()),
    }
}

fn decrement_counter(counter: &mut i64, counter_name: &str) -> HarnessResult<()> {
    if *counter <= 0 {
        return Err(format!("budget counter '{counter_name}' exhausted"));
    }

    *counter -= 1;
    Ok(())
}
