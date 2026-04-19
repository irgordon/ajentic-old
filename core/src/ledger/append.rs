use super::entry::LedgerEntry;
use super::integrity::{validate_entry, LedgerIntegrityError};

#[derive(Debug, Default, Clone)]
pub struct InMemoryLedger {
    entries: Vec<LedgerEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerAppendError {
    Integrity(LedgerIntegrityError),
}

impl InMemoryLedger {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }

    pub fn append(&mut self, entry: LedgerEntry) -> Result<(), LedgerAppendError> {
        let expected_revision = self
            .entries
            .last()
            .map(|existing| existing.revision + 1)
            .unwrap_or(1);

        validate_entry(&entry, expected_revision).map_err(LedgerAppendError::Integrity)?;
        self.entries.push(entry);
        Ok(())
    }
}
