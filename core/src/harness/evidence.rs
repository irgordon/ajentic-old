use std::collections::BTreeMap;

use crate::contracts::harness_state::Evidence;
use crate::contracts::planner_response::ReducedEvidence;

pub fn append_evidence(
    existing_evidence: &mut Vec<Evidence>,
    reduced_evidence: &ReducedEvidence,
) -> Result<(), String> {
    let mut known_ids: BTreeMap<String, bool> = BTreeMap::new();

    for item in existing_evidence.iter() {
        known_ids.insert(item.id.clone(), true);
    }

    for item in reduced_evidence.items.iter() {
        if known_ids.contains_key(&item.id) {
            return Err(format!("duplicate evidence id rejected: {}", item.id));
        }
        known_ids.insert(item.id.clone(), true);
    }

    for item in reduced_evidence.items.iter() {
        existing_evidence.push(Evidence {
            id: item.id.clone(),
            kind: item.kind.clone(),
            path: String::new(),
            lines: String::new(),
            summary: item.summary.clone(),
        });
    }

    Ok(())
}
