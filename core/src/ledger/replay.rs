use crate::contracts::harness_state::{
    Budgets, CurrentFocus, Evidence, HarnessState, HarnessStateStatus, PlannerTier,
    VerificationCheckStatus, VerificationStatus,
};

use super::entry::LedgerEntry;
use super::integrity::{validate_entry, LedgerIntegrityError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerReplayError {
    Integrity(LedgerIntegrityError),
    EvidenceSnapshotMismatch { revision: i64 },
}

#[must_use]
pub fn deterministic_genesis_state() -> HarnessState {
    HarnessState {
        task_id: String::new(),
        state_revision: 0,
        goal: String::new(),
        status: HarnessStateStatus::Active,
        planner_tier: PlannerTier::LocalDefault,
        current_focus: CurrentFocus {
            path: String::new(),
            window_start: 0,
            window_end: 0,
            focus_lines: Vec::new(),
        },
        hypotheses: Vec::new(),
        evidence: Vec::new(),
        recent_actions: Vec::new(),
        budgets: Budgets {
            remaining_edit_attempts: 0,
            remaining_verify_attempts: 0,
            remaining_escalations: 0,
            max_visible_lines: 0,
            max_search_results: 0,
        },
        verification_status: VerificationStatus {
            parse: VerificationCheckStatus::Unknown,
            lint: VerificationCheckStatus::Unknown,
            compile: VerificationCheckStatus::Unknown,
            tests: VerificationCheckStatus::Unknown,
        },
    }
}

pub fn replay(entries: &[LedgerEntry]) -> Result<HarnessState, LedgerReplayError> {
    let mut replay_state = deterministic_genesis_state();
    let mut expected_revision = replay_state.state_revision + 1;

    for entry in entries {
        validate_entry(entry, expected_revision).map_err(LedgerReplayError::Integrity)?;

        if !evidence_matches_snapshot(&entry.resulting_state.evidence, &entry.evidence_snapshot) {
            return Err(LedgerReplayError::EvidenceSnapshotMismatch {
                revision: entry.revision,
            });
        }

        replay_state = entry.resulting_state.clone();
        expected_revision += 1;
    }

    Ok(replay_state)
}

fn evidence_matches_snapshot(resulting_evidence: &[Evidence], snapshot: &[Evidence]) -> bool {
    resulting_evidence.len() == snapshot.len()
        && resulting_evidence
            .iter()
            .zip(snapshot.iter())
            .all(|(left, right)| {
                left.id == right.id
                    && left.kind == right.kind
                    && left.path == right.path
                    && left.lines == right.lines
                    && left.summary == right.summary
            })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::Value;

    use crate::contracts::harness_state::Evidence;
    use crate::contracts::planner_request::{Intent, PlannerRequest, ToolCall};
    use crate::contracts::planner_response::{
        NextStepMetadata, PlannerResponse, PolicyFeedback, ReducedEvidence, ToolOutcome,
    };

    use super::{deterministic_genesis_state, replay, LedgerReplayError};
    use crate::ledger::entry::LedgerEntry;
    use crate::ledger::integrity::LedgerIntegrityError;

    #[test]
    fn replay_returns_genesis_for_empty_entries() {
        let replayed = replay(&[]).expect("replay should return genesis for empty ledger");

        assert_eq!(replayed.state_revision, 0);
        assert!(replayed.evidence.is_empty());
    }

    #[test]
    fn replay_reconstructs_last_resulting_state() {
        let mut resulting_state = deterministic_genesis_state();
        resulting_state.state_revision = 1;
        resulting_state.task_id = String::from("task-1");
        resulting_state.goal = String::from("goal");
        resulting_state.evidence = vec![sample_evidence("ev-1", "summary-1")];

        let entries = vec![LedgerEntry {
            revision: 1,
            planner_request: sample_planner_request(),
            planner_response: sample_planner_response(),
            resulting_state: resulting_state.clone(),
            evidence_snapshot: resulting_state.evidence.clone(),
        }];

        let replayed = replay(&entries).expect("replay should return reconstructed state");
        assert_eq!(replayed.state_revision, 1);
        assert_eq!(replayed.task_id, "task-1");
        assert_eq!(replayed.evidence[0].id, "ev-1");
    }

    #[test]
    fn replay_rejects_revision_order_violations() {
        let mut resulting_state = deterministic_genesis_state();
        resulting_state.state_revision = 2;
        resulting_state.evidence = vec![sample_evidence("ev-1", "summary-1")];

        let entries = vec![LedgerEntry {
            revision: 2,
            planner_request: sample_planner_request(),
            planner_response: sample_planner_response(),
            resulting_state: resulting_state.clone(),
            evidence_snapshot: resulting_state.evidence.clone(),
        }];

        let err = replay(&entries).expect_err("replay should fail on invalid sequence");
        assert_eq!(
            err,
            LedgerReplayError::Integrity(LedgerIntegrityError::InvalidRevisionSequence {
                expected: 1,
                found: 2,
            })
        );
    }

    #[test]
    fn replay_rejects_evidence_snapshot_mismatch() {
        let mut resulting_state = deterministic_genesis_state();
        resulting_state.state_revision = 1;
        resulting_state.evidence = vec![sample_evidence("ev-1", "summary-1")];

        let entries = vec![LedgerEntry {
            revision: 1,
            planner_request: sample_planner_request(),
            planner_response: sample_planner_response(),
            resulting_state,
            evidence_snapshot: vec![sample_evidence("ev-1", "different-summary")],
        }];

        let err = replay(&entries).expect_err("replay should fail on evidence mismatch");
        assert_eq!(
            err,
            LedgerReplayError::EvidenceSnapshotMismatch { revision: 1 }
        );
    }

    fn sample_planner_request() -> PlannerRequest {
        PlannerRequest {
            task_id: String::from("task-1"),
            state_revision: 0,
            planner_id: String::from("planner-1"),
            intent: Intent::Read,
            rationale_summary: String::from("reason"),
            expected_outcome: String::from("outcome"),
            tool_call: ToolCall {
                name: String::from("open_file"),
                args: BTreeMap::new(),
            },
            fallback: None,
        }
    }

    fn sample_planner_response() -> PlannerResponse {
        PlannerResponse {
            accepted: true,
            state_revision: 1,
            tool_outcome: ToolOutcome {
                name: String::from("open_file"),
                payload: BTreeMap::from([(String::from("ok"), Value::Bool(true))]),
            },
            reduced_evidence: ReducedEvidence { items: Vec::new() },
            policy_feedback: PolicyFeedback {
                status_label: String::from("ok"),
                messages: Vec::new(),
            },
            next_step_metadata: NextStepMetadata {
                step_label: String::from("done"),
                tags: Vec::new(),
            },
        }
    }

    fn sample_evidence(id: &str, summary: &str) -> Evidence {
        Evidence {
            id: id.to_string(),
            kind: String::from("observation"),
            path: String::from(""),
            lines: String::from(""),
            summary: summary.to_string(),
        }
    }
}
