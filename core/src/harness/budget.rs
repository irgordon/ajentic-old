use crate::contracts::harness_state::Budgets;
use crate::contracts::planner_request::Intent;

pub fn apply_budget_updates(budgets: &mut Budgets, intent: &Intent) {
    match intent {
        Intent::Edit => decrement_if_positive(&mut budgets.remaining_edit_attempts),
        Intent::Verify => decrement_if_positive(&mut budgets.remaining_verify_attempts),
        Intent::Escalate => decrement_if_positive(&mut budgets.remaining_escalations),
        Intent::Search | Intent::Read | Intent::Summarize | Intent::Stop => {}
    }
}
// Phase 3 behavior:
// Budget counters decrement deterministically but do not enforce hard limits.
// Exhausted counters remain at zero.
// Enforcement decisions are introduced in later phases.
fn decrement_if_positive(value: &mut i64) {
    if *value > 0 {
        *value -= 1;
    }
}
