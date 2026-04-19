use crate::contracts::harness_state::HarnessState;
use crate::contracts::planner_request::PlannerRequest;
use crate::contracts::planner_response::PlannerResponse;
use crate::contracts::state_packet::StatePacket;

use super::budget;
use super::evidence;
use super::state_machine;
use super::transitions;
use super::validator;

pub fn execute_transition(
    harness_state: &HarnessState,
    planner_request: &PlannerRequest,
    planner_response: &PlannerResponse,
) -> Result<(HarnessState, StatePacket), String> {
    validator::validate_planner_request(planner_request, harness_state)?;
    validator::verify_contract_conformance(planner_request, planner_response, harness_state)?;

    let mut next_harness_state = harness_state.clone();

    transitions::apply_planner_response(&mut next_harness_state, planner_response)?;
    transitions::increment_state_revision(&mut next_harness_state);
    budget::apply_budget_updates(&mut next_harness_state.budgets, &planner_request.intent);
    evidence::append_evidence(
        &mut next_harness_state.evidence,
        &planner_response.reduced_evidence,
    )?;

    let state_packet = state_machine::generate_state_packet(&next_harness_state);
    Ok((next_harness_state, state_packet))
}
