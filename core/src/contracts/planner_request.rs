use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlannerRequest {
    pub task_id: String,
    pub state_revision: i64,
    pub planner_id: String,
    pub intent: Intent,
    pub rationale_summary: String,
    pub expected_outcome: String,
    pub tool_call: ToolCall,
    pub fallback: Option<Fallback>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Intent {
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
pub struct ToolCall {
    pub name: String,
    pub args: BTreeMap<String, Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Fallback {
    pub name: String,
    pub args: BTreeMap<String, Value>,
}
