use crate::contracts::harness_state::{HarnessState, HypothesisStatus};
use crate::contracts::state_packet::{
    ActiveHypothesis, Budgets, CurrentWindow, DecisionGradeEvidence, RecentDiffSummary, StatePacket,
};

pub fn generate_state_packet(harness_state: &HarnessState) -> StatePacket {
    let active_hypotheses = harness_state
        .hypotheses
        .iter()
        .map(|hypothesis| ActiveHypothesis {
            id: hypothesis.id.clone(),
            text: hypothesis.text.clone(),
            status: hypothesis_status_label(&hypothesis.status),
        })
        .collect();

    let decision_grade_evidence = harness_state
        .evidence
        .iter()
        .map(|evidence| DecisionGradeEvidence {
            id: evidence.id.clone(),
            kind: evidence.kind.clone(),
            summary: evidence.summary.clone(),
        })
        .collect();

    let recent_action_summary = harness_state
        .recent_actions
        .last()
        .cloned()
        .unwrap_or_else(String::new);

    StatePacket {
        task_summary: harness_state.goal.clone(),
        active_hypotheses,
        decision_grade_evidence,
        current_window: CurrentWindow {
            path: harness_state.current_focus.path.clone(),
            start: harness_state.current_focus.window_start,
            end: harness_state.current_focus.window_end,
            focus_lines: harness_state.current_focus.focus_lines.clone(),
        },
        recent_diff_summary: RecentDiffSummary {
            files: Vec::new(),
            summary: String::new(),
        },
        budgets: Budgets {
            remaining_edit_attempts: harness_state.budgets.remaining_edit_attempts,
            remaining_verify_attempts: harness_state.budgets.remaining_verify_attempts,
            remaining_escalations: harness_state.budgets.remaining_escalations,
            max_visible_lines: harness_state.budgets.max_visible_lines,
            max_search_results: harness_state.budgets.max_search_results,
        },
        primary_failure_summaries: Vec::new(),
        recent_action_summary,
    }
}

fn hypothesis_status_label(status: &HypothesisStatus) -> String {
    match status {
        HypothesisStatus::Active => String::from("active"),
        HypothesisStatus::Supported => String::from("supported"),
        HypothesisStatus::Rejected => String::from("rejected"),
        HypothesisStatus::Deferred => String::from("deferred"),
    }
}
