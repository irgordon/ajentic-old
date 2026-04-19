use super::entry::LedgerEntry;
use super::integrity;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconstructedState {
    pub revision: i64,
    pub resulting_state: String,
    pub evidence_snapshot: String,
}

impl Default for ReconstructedState {
    fn default() -> Self {
        Self {
            revision: 0,
            resulting_state: String::new(),
            evidence_snapshot: String::new(),
        }
    }
}

pub fn replay(entries: &[LedgerEntry]) -> Result<ReconstructedState, String> {
    let trace = replay_with_trace(entries)?;
    Ok(trace.last().cloned().unwrap_or_default())
}

pub fn replay_with_trace(entries: &[LedgerEntry]) -> Result<Vec<ReconstructedState>, String> {
    integrity::validate_revision_sequence(entries)?;

    let mut reconstructed = Vec::with_capacity(entries.len());

    for entry in entries.iter() {
        integrity::validate_entry(entry)?;
        reconstructed.push(ReconstructedState {
            revision: entry.revision,
            resulting_state: entry.resulting_state.clone(),
            evidence_snapshot: entry.evidence_snapshot.clone(),
        });
    }

    Ok(reconstructed)
}

pub fn replay_serialized(serialized_entries: &[Vec<u8>]) -> Result<ReconstructedState, String> {
    let mut entries = Vec::with_capacity(serialized_entries.len());

    for bytes in serialized_entries.iter() {
        let entry = LedgerEntry::deserialize_compact_json(bytes)?;
        entries.push(entry);
    }

    replay(&entries)
}
