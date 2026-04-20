use crate::ledger::entry::LedgerEntry;
use serde::Serialize;

pub const NORMALIZATION_VERSION: u32 = 1;
pub const NORMALIZATION_ENVIRONMENT_VERSION: &str = "ajentic-phase6-env-v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NormalizationUnit {
    Entry,
    Ledger,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NormalizedEntry {
    pub normalization_version: u32,
    pub environment_version: &'static str,
    pub unit: NormalizationUnit,
    pub revision: i64,
    pub projection: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NormalizedLedger {
    pub normalization_version: u32,
    pub environment_version: &'static str,
    pub unit: NormalizationUnit,
    pub entries: Vec<NormalizedEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalizationError {
    ProjectionSchemaIncompatible(&'static str),
    DeterministicSerializationInfeasible(String),
}

#[derive(Serialize)]
struct EntryProjectionRef<'a> {
    revision: i64,
    planner_request: &'a crate::contracts::planner_request::PlannerRequest,
    planner_response: &'a crate::contracts::planner_response::PlannerResponse,
    resulting_state: &'a crate::contracts::harness_state::HarnessState,
    evidence_snapshot: &'a [crate::contracts::harness_state::Evidence],
}

pub fn normalize_entry(entry: &LedgerEntry) -> Result<NormalizedEntry, NormalizationError> {
    ensure_projection_environment()?;

    let projection = serde_json::to_string(&EntryProjectionRef {
        revision: entry.revision,
        planner_request: &entry.planner_request,
        planner_response: &entry.planner_response,
        resulting_state: &entry.resulting_state,
        evidence_snapshot: &entry.evidence_snapshot,
    })
    .map_err(|error| NormalizationError::DeterministicSerializationInfeasible(error.to_string()))?;

    Ok(NormalizedEntry {
        normalization_version: NORMALIZATION_VERSION,
        environment_version: NORMALIZATION_ENVIRONMENT_VERSION,
        unit: NormalizationUnit::Entry,
        revision: entry.revision,
        projection,
    })
}

pub fn normalize_ledger(entries: &[LedgerEntry]) -> Result<NormalizedLedger, NormalizationError> {
    ensure_projection_environment()?;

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

fn ensure_projection_environment() -> Result<(), NormalizationError> {
    if NORMALIZATION_ENVIRONMENT_VERSION.is_empty() {
        return Err(NormalizationError::ProjectionSchemaIncompatible(
            "declared normalization environment version must be non-empty",
        ));
    }

    Ok(())
}
