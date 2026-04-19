use super::entry::LedgerEntry;
use super::integrity;

#[derive(Clone, Debug, Default)]
pub struct Ledger {
    entries: Vec<LedgerEntry>,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn append(&mut self, entry: LedgerEntry) -> Result<(), String> {
        let expected_revision = (self.entries.len() as i64) + 1;
        if entry.revision != expected_revision {
            return Err(format!(
                "ledger append rejected: expected revision {}, got {}",
                expected_revision, entry.revision
            ));
        }

        integrity::validate_entry(&entry)?;
        self.entries.push(entry);
        Ok(())
    }

    pub fn append_transition(
        &mut self,
        revision: i64,
        planner_request: impl Into<String>,
        planner_response: impl Into<String>,
        resulting_state: impl Into<String>,
        evidence_snapshot: impl Into<String>,
    ) -> Result<(), String> {
        let entry = LedgerEntry::new(
            revision,
            planner_request,
            planner_response,
            resulting_state,
            evidence_snapshot,
        );
        self.append(entry)
    }
}
