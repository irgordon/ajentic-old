use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HarnessState {
    pub task_id: String,
    pub state_revision: i64,
    pub goal: String,
    pub status: HarnessStateStatus,
    pub planner_tier: HarnessStatePlannerTier,
    pub current_focus: HarnessStateCurrentFocus,
    pub hypotheses: Vec<HarnessStateHypothesis>,
    pub evidence: Vec<HarnessStateEvidence>,
    pub recent_actions: Vec<String>,
    pub budgets: HarnessStateBudgets,
    pub verification_status: HarnessStateVerificationStatus,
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
pub enum HarnessStatePlannerTier {
    #[serde(rename = "local_default")]
    LocalDefault,
    #[serde(rename = "hosted_escalation")]
    HostedEscalation,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HarnessStateCurrentFocus {
    pub path: String,
    pub window_start: i64,
    pub window_end: i64,
    pub focus_lines: Vec<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HarnessStateHypothesis {
    pub id: String,
    pub text: String,
    pub status: HarnessStateHypothesisStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum HarnessStateHypothesisStatus {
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
pub struct HarnessStateEvidence {
    pub id: String,
    pub kind: String,
    pub path: String,
    pub lines: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HarnessStateBudgets {
    pub remaining_edit_attempts: i64,
    pub remaining_verify_attempts: i64,
    pub remaining_escalations: i64,
    pub max_visible_lines: i64,
    pub max_search_results: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HarnessStateVerificationStatus {
    pub parse: HarnessStateVerificationStatusParse,
    pub lint: HarnessStateVerificationStatusLint,
    pub compile: HarnessStateVerificationStatusCompile,
    pub tests: HarnessStateVerificationStatusTests,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum HarnessStateVerificationStatusParse {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum HarnessStateVerificationStatusLint {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum HarnessStateVerificationStatusCompile {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum HarnessStateVerificationStatusTests {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
}
