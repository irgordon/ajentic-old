use crate::contracts::harness_state::{Evidence, HarnessState};
use crate::contracts::planner_response::PlannerResponse;
use crate::harness::HarnessResult;

pub fn append_evidence(harness_state: &mut HarnessState, planner_response: &PlannerResponse) -> HarnessResult<()> {
    if planner_response.reduced_evidence.items.is_empty() {
        return Ok(());
    }

    let path = planner_response
        .tool_outcome
        .payload
        .get("path")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "planner_response.tool_outcome.payload.path must be a string".to_string())?;

    let lines = planner_response
        .tool_outcome
        .payload
        .get("lines")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "planner_response.tool_outcome.payload.lines must be a string".to_string())?;

    for reduced_item in &planner_response.reduced_evidence.items {
        if harness_state.evidence.iter().any(|existing| existing.id == reduced_item.id) {
            continue;
        }

        harness_state.evidence.push(Evidence {
            id: reduced_item.id.clone(),
            kind: reduced_item.kind.clone(),
            path: path.to_string(),
            lines: lines.to_string(),
            summary: reduced_item.summary.clone(),
        });
    }

    Ok(())
}
