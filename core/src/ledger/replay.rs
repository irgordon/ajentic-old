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

        let mut next_state = entry.resulting_state.clone();
        next_state.evidence = entry.evidence_snapshot.clone();

        reconstructed_state = next_state;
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
