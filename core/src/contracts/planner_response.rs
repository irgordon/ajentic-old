use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerResponse {
    pub accepted: bool,
    pub state_revision: i64,
    pub tool_outcome: PlannerResponseToolOutcome,
    pub reduced_evidence: PlannerResponseReducedEvidence,
    pub policy_feedback: PlannerResponsePolicyFeedback,
    pub next_step_metadata: PlannerResponseNextStepMetadata,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerResponseToolOutcome {
    pub name: String,
    pub payload: Value,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerResponseReducedEvidence {
    pub items: Vec<PlannerResponseReducedEvidenceItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerResponseReducedEvidenceItem {
    pub id: String,
    pub kind: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerResponsePolicyFeedback {
    pub status_label: String,
    pub messages: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerResponseNextStepMetadata {
    pub step_label: String,
    pub tags: Vec<String>,
}
