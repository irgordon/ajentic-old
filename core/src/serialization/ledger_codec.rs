use crate::contracts::harness_state::{Evidence, HarnessState};
use crate::contracts::planner_request::PlannerRequest;
use crate::contracts::planner_response::PlannerResponse;
use crate::ledger::entry::LedgerEntry;
use serde::{Deserialize, Serialize};

const SERIALIZATION_VERSION: u32 = 1;

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct SerializedLedgerEntryRef<'a> {
    version: u32,
    entry: LedgerEntryRef<'a>,
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct LedgerEntryRef<'a> {
    revision: i64,
    planner_request: &'a PlannerRequest,
    planner_response: &'a PlannerResponse,
    resulting_state: &'a HarnessState,
    evidence_snapshot: &'a [Evidence],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SerializedLedgerEntryOwned {
    version: u32,
    entry: LedgerEntryOwned,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LedgerEntryOwned {
    revision: i64,
    planner_request: PlannerRequest,
    planner_response: PlannerResponse,
    resulting_state: HarnessState,
    evidence_snapshot: Vec<Evidence>,
}

#[must_use]
pub fn serialize_entry(entry: &LedgerEntry) -> Vec<u8> {
    let encoded = SerializedLedgerEntryRef {
        version: SERIALIZATION_VERSION,
        entry: LedgerEntryRef {
            revision: entry.revision,
            planner_request: &entry.planner_request,
            planner_response: &entry.planner_response,
            resulting_state: &entry.resulting_state,
            evidence_snapshot: &entry.evidence_snapshot,
        },
    };

    serde_json::to_vec(&encoded).unwrap_or_else(|error| {
        panic!(
            "serialization of typed LedgerEntry should succeed for valid contract types: {error}"
        )
    })
}

pub fn deserialize_entry(bytes: &[u8]) -> Result<LedgerEntry, String> {
    let decoded: SerializedLedgerEntryOwned = serde_json::from_slice(bytes)
        .map_err(|error| format!("failed to deserialize ledger entry: {error}"))?;

    if decoded.version != SERIALIZATION_VERSION {
        return Err(format!(
            "unsupported ledger serialization version: expected {}, found {}",
            SERIALIZATION_VERSION, decoded.version
        ));
    }

    Ok(LedgerEntry {
        revision: decoded.entry.revision,
        planner_request: decoded.entry.planner_request,
        planner_response: decoded.entry.planner_response,
        resulting_state: decoded.entry.resulting_state,
        evidence_snapshot: decoded.entry.evidence_snapshot,
    })
}
