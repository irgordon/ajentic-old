use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EventLogEntry {
    pub sequence_number: i64,
    pub task_id: String,
    pub state_revision_before: i64,
    pub state_revision_after: i64,
    pub planner_id: String,
    pub request_digest: String,
    pub tool_result_digest: String,
    pub policy_decision_digest: String,
    pub verifier_outcome_digest: String,
}
