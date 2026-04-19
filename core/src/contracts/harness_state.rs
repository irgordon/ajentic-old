use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HarnessState {
    pub task_id: String,
    pub state_revision: i64,
    pub goal: String,
    pub status: HarnessStateStatus,
    pub planner_tier: PlannerTier,
    pub current_focus: CurrentFocus,
    pub hypotheses: Vec<Hypothesis>,
    pub evidence: Vec<Evidence>,
    pub recent_actions: Vec<String>,
    pub budgets: Budgets,
    pub verification_status: VerificationStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum HarnessStateStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "complete")]
    Complete,
    #[serde(rename = "blocked")]
    Blocked,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PlannerTier {
    #[serde(rename = "local_default")]
    LocalDefault,
    #[serde(rename = "hosted_escalation")]
    HostedEscalation,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CurrentFocus {
    pub path: String,
    pub window_start: i64,
    pub window_end: i64,
    pub focus_lines: Vec<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Hypothesis {
    pub id: String,
    pub text: String,
    pub status: HypothesisStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum HypothesisStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "supported")]
    Supported,
    #[serde(rename = "rejected")]
    Rejected,
    #[serde(rename = "deferred")]
    Deferred,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Evidence {
    pub id: String,
    pub kind: String,
    pub path: String,
    pub lines: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Budgets {
    pub remaining_edit_attempts: i64,
    pub remaining_verify_attempts: i64,
    pub remaining_escalations: i64,
    pub max_visible_lines: i64,
    pub max_search_results: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VerificationStatus {
    pub parse: VerificationCheckStatus,
    pub lint: VerificationCheckStatus,
    pub compile: VerificationCheckStatus,
    pub tests: VerificationCheckStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum VerificationCheckStatus {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
}
