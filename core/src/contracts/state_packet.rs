use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatePacket {
    pub task_summary: String,
    pub active_hypotheses: Vec<ActiveHypothesis>,
    pub decision_grade_evidence: Vec<DecisionGradeEvidence>,
    pub current_window: CurrentWindow,
    pub recent_diff_summary: RecentDiffSummary,
    pub budgets: Budgets,
    pub primary_failure_summaries: Vec<String>,
    pub recent_action_summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActiveHypothesis {
    pub id: String,
    pub text: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DecisionGradeEvidence {
    pub id: String,
    pub kind: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CurrentWindow {
    pub path: String,
    pub start: i64,
    pub end: i64,
    pub focus_lines: Vec<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecentDiffSummary {
    pub files: Vec<String>,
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
