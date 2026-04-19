use crate::contracts::harness_state::{Evidence, HarnessState};
use crate::contracts::planner_request::PlannerRequest;
use crate::contracts::planner_response::PlannerResponse;

#[derive(Debug, Clone)]
pub struct LedgerEntry {
    pub revision: i64,
    pub planner_request: PlannerRequest,
    pub planner_response: PlannerResponse,
    pub resulting_state: HarnessState,
    pub evidence_snapshot: Vec<Evidence>,
}
