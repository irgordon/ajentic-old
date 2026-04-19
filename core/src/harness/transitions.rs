use crate::contracts::harness_state::HarnessState;
use crate::contracts::planner_request::PlannerRequest;
use crate::contracts::planner_response::PlannerResponse;
use crate::contracts::state_packet::StatePacket;
use crate::harness::budget::apply_budget_updates;
use crate::harness::evidence::append_evidence;
use crate::harness::executor::generate_state_packet;
use crate::harness::state_machine::{apply_state_transition, increment_state_revision};
use crate::harness::validator::{validate_planner_request, verify_contract_conformance};
use crate::harness::HarnessResult;

pub fn execute_transition(
    harness_state: &HarnessState,
    planner_request: &PlannerRequest,
    planner_response: &PlannerResponse,
) -> HarnessResult<(HarnessState, StatePacket)> {
    validate_planner_request(harness_state, planner_request)?;
    verify_contract_conformance(planner_request, planner_response)?;

    let mut next_state = harness_state.clone();

    apply_state_transition(&mut next_state, planner_response);
    increment_state_revision(&mut next_state);
    apply_budget_updates(&mut next_state, planner_request)?;
    append_evidence(&mut next_state, planner_response)?;

    let state_packet = generate_state_packet(&next_state);

    Ok((next_state, state_packet))
}
