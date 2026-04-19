use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerRequest {
    pub task_id: String,
    pub state_revision: i64,
    pub planner_id: String,
    pub intent: PlannerRequestIntent,
    pub rationale_summary: String,
    pub expected_outcome: String,
    pub tool_call: PlannerRequestToolCall,
    pub fallback: Option<PlannerRequestFallback>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PlannerRequestIntent {
    #[serde(rename = "search")]
    Search,
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "verify")]
    Verify,
    #[serde(rename = "summarize")]
    Summarize,
    #[serde(rename = "escalate")]
    Escalate,
    #[serde(rename = "stop")]
    Stop,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerRequestToolCall {
    pub name: String,
    pub args: Value,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerRequestFallback {
    pub name: String,
    pub args: Value,
}
