use crate::contracts::harness_state::{
    Budgets, CurrentFocus, HarnessState, HarnessStateStatus, PlannerTier, VerificationCheckStatus,
    VerificationStatus,
};

use super::entry::LedgerEntry;
use super::integrity::{validate_entry, LedgerIntegrityError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerReplayError {
    Integrity(LedgerIntegrityError),
}

pub fn replay_ledger(entries: &[LedgerEntry]) -> Result<HarnessState, LedgerReplayError> {
    let mut reconstructed_state = deterministic_genesis_state();
    let mut expected_revision = reconstructed_state.state_revision + 1;

    for entry in entries {
        validate_entry(entry, expected_revision).map_err(LedgerReplayError::Integrity)?;

        reconstructed_state = entry.resulting_state.clone();
        reconstructed_state.evidence = entry.evidence_snapshot.clone();
        expected_revision += 1;
    }

    Ok(reconstructed_state)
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::contracts::harness_state::{
        Budgets, CurrentFocus, Evidence, HarnessState, HarnessStateStatus, PlannerTier,
        VerificationCheckStatus, VerificationStatus,
    };
    use crate::contracts::planner_request::{Intent, PlannerRequest, ToolCall};
    use crate::contracts::planner_response::{
        NextStepMetadata, PlannerResponse, PolicyFeedback, ReducedEvidence, ToolOutcome,
    };

    use super::{deterministic_genesis_state, replay_ledger, LedgerReplayError};
    use crate::ledger::entry::LedgerEntry;
    use crate::ledger::integrity::LedgerIntegrityError;

    #[test]
    fn replay_empty_returns_genesis() {
        let replayed = replay_ledger(&[]).expect("empty replay should succeed");
        let genesis = deterministic_genesis_state();

        assert_eq!(replayed.state_revision, genesis.state_revision);
        assert_eq!(replayed.task_id, genesis.task_id);
        assert!(replayed.hypotheses.is_empty());
        assert!(replayed.evidence.is_empty());
        assert!(replayed.recent_actions.is_empty());
        assert_eq!(replayed.budgets.max_visible_lines, 0);
        assert_eq!(replayed.budgets.max_search_results, 0);
    }

    #[test]
    fn replay_applies_entries_in_provided_order() {
        let entry_one = sample_entry(
            1,
            sample_state(1, vec![sample_evidence("e-1")], 7),
            vec![sample_evidence("e-1")],
        );

        let entry_two = sample_entry(
            2,
            sample_state(2, vec![sample_evidence("ignored-by-replay")], 5),
            vec![sample_evidence("e-1"), sample_evidence("e-2")],
        );

        let replayed = replay_ledger(&[entry_one, entry_two]).expect("replay should succeed");

        assert_eq!(replayed.state_revision, 2);
        assert_eq!(replayed.budgets.remaining_edit_attempts, 5);
        assert_eq!(replayed.evidence.len(), 2);
        assert_eq!(replayed.evidence[0].id, "e-1");
        assert_eq!(replayed.evidence[1].id, "e-2");
    }

    #[test]
    fn replay_returns_integrity_error_for_invalid_order() {
        let bad_entry = sample_entry(2, sample_state(2, vec![sample_evidence("e-1")], 4), vec![]);

        let replayed = replay_ledger(&[bad_entry]);

        match replayed {
            Err(LedgerReplayError::Integrity(LedgerIntegrityError::InvalidRevisionSequence {
                expected,
                found,
            })) => {
                assert_eq!(expected, 1);
                assert_eq!(found, 2);
            }
            _ => panic!("expected invalid revision sequence error"),
        }
    }

    #[test]
    fn deterministic_genesis_is_stable() {
        let first = deterministic_genesis_state();
        let second = deterministic_genesis_state();

        assert_eq!(first.state_revision, second.state_revision);
        assert_eq!(first.task_id, second.task_id);
        assert_eq!(first.goal, second.goal);
        assert!(matches!(first.status, HarnessStateStatus::Active));
        assert!(matches!(second.status, HarnessStateStatus::Active));
        assert!(matches!(first.planner_tier, PlannerTier::LocalDefault));
        assert!(matches!(second.planner_tier, PlannerTier::LocalDefault));
        assert_eq!(first.current_focus.path, second.current_focus.path);
        assert_eq!(
            first.current_focus.window_start,
            second.current_focus.window_start
        );
        assert_eq!(
            first.current_focus.window_end,
            second.current_focus.window_end
        );
        assert_eq!(
            first.current_focus.focus_lines,
            second.current_focus.focus_lines
        );
        assert_eq!(
            first.budgets.remaining_edit_attempts,
            second.budgets.remaining_edit_attempts
        );
        assert_eq!(
            first.budgets.remaining_verify_attempts,
            second.budgets.remaining_verify_attempts
        );
        assert_eq!(
            first.budgets.remaining_escalations,
            second.budgets.remaining_escalations
        );
        assert_eq!(
            first.budgets.max_visible_lines,
            second.budgets.max_visible_lines
        );
        assert_eq!(
            first.budgets.max_search_results,
            second.budgets.max_search_results
        );
        assert!(matches!(
            first.verification_status.parse,
            VerificationCheckStatus::Unknown
        ));
        assert!(matches!(
            second.verification_status.parse,
            VerificationCheckStatus::Unknown
        ));
    }

    fn sample_entry(
        revision: i64,
        resulting_state: HarnessState,
        evidence_snapshot: Vec<Evidence>,
    ) -> LedgerEntry {
        LedgerEntry {
            revision,
            planner_request: PlannerRequest {
                task_id: String::from("task-1"),
                state_revision: revision - 1,
                planner_id: String::from("planner"),
                intent: Intent::Read,
                rationale_summary: String::from("rationale"),
                expected_outcome: String::from("outcome"),
                tool_call: ToolCall {
                    name: String::from("open_file"),
                    args: BTreeMap::new(),
                },
                fallback: None,
            },
            planner_response: PlannerResponse {
                accepted: true,
                state_revision: revision - 1,
                tool_outcome: ToolOutcome {
                    name: String::from("open_file"),
                    payload: BTreeMap::new(),
                },
                reduced_evidence: ReducedEvidence { items: Vec::new() },
                policy_feedback: PolicyFeedback {
                    status_label: String::from("ok"),
                    messages: Vec::new(),
                },
                next_step_metadata: NextStepMetadata {
                    step_label: String::from("next"),
                    tags: Vec::new(),
                },
            },
            resulting_state,
            evidence_snapshot,
        }
    }

    fn sample_state(
        revision: i64,
        evidence: Vec<Evidence>,
        remaining_edit_attempts: i64,
    ) -> HarnessState {
        HarnessState {
            task_id: String::from("task-1"),
            state_revision: revision,
            goal: String::from("goal"),
            status: HarnessStateStatus::Active,
            planner_tier: PlannerTier::LocalDefault,
            current_focus: CurrentFocus {
                path: String::from("/tmp/file.rs"),
                window_start: 1,
                window_end: 20,
                focus_lines: vec![2, 3],
            },
            hypotheses: Vec::new(),
            evidence,
            recent_actions: vec![String::from("open_file")],
            budgets: Budgets {
                remaining_edit_attempts,
                remaining_verify_attempts: 3,
                remaining_escalations: 1,
                max_visible_lines: 80,
                max_search_results: 50,
            },
            verification_status: VerificationStatus {
                parse: VerificationCheckStatus::Unknown,
                lint: VerificationCheckStatus::Unknown,
                compile: VerificationCheckStatus::Unknown,
                tests: VerificationCheckStatus::Unknown,
            },
        }
    }

    fn sample_evidence(id: &str) -> Evidence {
        Evidence {
            id: id.to_string(),
            kind: String::from("read"),
            path: String::from("/tmp/file.rs"),
            lines: String::from("1-2"),
            summary: String::from("summary"),
        }
    }
}
