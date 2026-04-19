use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatePacket {
    pub task_summary: String,
    pub active_hypotheses: Vec<StatePacketActiveHypothesis>,
    pub decision_grade_evidence: Vec<StatePacketDecisionGradeEvidence>,
    pub current_window: StatePacketCurrentWindow,
    pub recent_diff_summary: StatePacketRecentDiffSummary,
    pub budgets: StatePacketBudgets,
    pub primary_failure_summaries: Vec<String>,
    pub recent_action_summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatePacketActiveHypothesis {
    pub id: String,
    pub text: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatePacketDecisionGradeEvidence {
    pub id: String,
    pub kind: String,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatePacketCurrentWindow {
    pub path: String,
    pub start: i64,
    pub end: i64,
    pub focus_lines: Vec<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatePacketRecentDiffSummary {
    pub files: Vec<String>,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatePacketBudgets {
    pub remaining_edit_attempts: i64,
    pub remaining_verify_attempts: i64,
    pub remaining_escalations: i64,
    pub max_visible_lines: i64,
    pub max_search_results: i64,
}
