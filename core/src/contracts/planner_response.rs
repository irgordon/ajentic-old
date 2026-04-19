use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerResponse {
    pub accepted: bool,
    pub state_revision: i64,
    pub tool_outcome: ToolOutcome,
    pub reduced_evidence: ReducedEvidence,
    pub policy_feedback: PolicyFeedback,
    pub next_step_metadata: NextStepMetadata,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ToolOutcome {
    pub name: String,
    pub payload: BTreeMap<String, Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReducedEvidence {
    pub items: Vec<ReducedEvidenceItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReducedEvidenceItem {
    pub id: String,
    pub kind: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolicyFeedback {
    pub status_label: String,
    pub messages: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NextStepMetadata {
    pub step_label: String,
    pub tags: Vec<String>,
}
