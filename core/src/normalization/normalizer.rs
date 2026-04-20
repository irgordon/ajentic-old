use crate::ledger::entry::LedgerEntry;

pub const NORMALIZATION_VERSION: u32 = 1;
pub const NORMALIZATION_ENVIRONMENT_VERSION: &str = "ajentic-phase6-env-v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalizationUnit {
    Entry,
    Ledger,
}

#[derive(Debug, Clone)]
pub struct NormalizedEntry {
    pub normalization_version: u32,
    pub environment_version: &'static str,
    pub unit: NormalizationUnit,
    pub entry: LedgerEntry,
}

#[derive(Debug, Clone)]
pub struct NormalizedLedger {
    pub normalization_version: u32,
    pub environment_version: &'static str,
    pub unit: NormalizationUnit,
    pub entries: Vec<NormalizedEntry>,
}

#[derive(Debug, Clone)]
pub enum NormalizationError {}

pub fn normalize_entry(entry: &LedgerEntry) -> Result<NormalizedEntry, NormalizationError> {
    Ok(NormalizedEntry {
        normalization_version: NORMALIZATION_VERSION,
        environment_version: NORMALIZATION_ENVIRONMENT_VERSION,
        unit: NormalizationUnit::Entry,
        entry: entry.clone(),
    })
}

pub fn normalize_ledger(entries: &[LedgerEntry]) -> Result<NormalizedLedger, NormalizationError> {
    let mut normalized_entries = Vec::with_capacity(entries.len());
    for entry in entries {
        normalized_entries.push(normalize_entry(entry)?);
    }

    Ok(NormalizedLedger {
        normalization_version: NORMALIZATION_VERSION,
        environment_version: NORMALIZATION_ENVIRONMENT_VERSION,
        unit: NormalizationUnit::Ledger,
        entries: normalized_entries,
    })
}
