use std::collections::BTreeSet;

use super::entry::LedgerEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerIntegrityError {
    InvalidRevisionSequence { expected: i64, found: i64 },
    InvalidStateRevision { expected: i64, found: i64 },
    DuplicateEvidenceId { id: String },
}

pub fn validate_entry(
    entry: &LedgerEntry,
    expected_revision: i64,
) -> Result<(), LedgerIntegrityError> {
    if entry.revision != expected_revision {
        return Err(LedgerIntegrityError::InvalidRevisionSequence {
            expected: expected_revision,
            found: entry.revision,
        });
    }

    if entry.resulting_state.state_revision != entry.revision {
        return Err(LedgerIntegrityError::InvalidStateRevision {
            expected: entry.revision,
            found: entry.resulting_state.state_revision,
        });
    }

    let mut seen_evidence_ids: BTreeSet<&str> = BTreeSet::new();
    for evidence in &entry.evidence_snapshot {
        if !seen_evidence_ids.insert(evidence.id.as_str()) {
            return Err(LedgerIntegrityError::DuplicateEvidenceId {
                id: evidence.id.clone(),
            });
        }
    }

    Ok(())
}
