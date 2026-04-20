use std::collections::BTreeSet;

use crate::contracts::harness_state::{
    Budgets, CurrentFocus, Evidence, HarnessState, HarnessStateStatus, Hypothesis,
    HypothesisStatus, PlannerTier, VerificationCheckStatus, VerificationStatus,
};
use crate::contracts::planner_request::{Fallback, Intent, PlannerRequest, ToolCall};
use crate::contracts::planner_response::{
    NextStepMetadata, PlannerResponse, PolicyFeedback, ReducedEvidence, ReducedEvidenceItem,
    ToolOutcome,
};
use crate::ledger::entry::LedgerEntry;
use serde_json::Value;

const NORMALIZATION_VERSION: &str = "phase6-task2-v1";
const DECLARED_ENVIRONMENT: &str = "rust-std-2021";
const UNIT_SCOPE: &str = "ledger_entry";

pub fn normalize_entry(entry: &LedgerEntry) -> Result<String, &'static str> {
    validate_entry_for_normalization(entry)?;

    let mut normalized = String::new();
    normalized.push('{');
    append_string_field("normalization_version", NORMALIZATION_VERSION, &mut normalized);
    normalized.push(',');
    append_string_field("declared_environment", DECLARED_ENVIRONMENT, &mut normalized);
    normalized.push(',');
    append_string_field("unit_scope", UNIT_SCOPE, &mut normalized);
    normalized.push(',');
    append_entry_field(entry, &mut normalized);
    normalized.push('}');

    Ok(normalized)
}

fn validate_entry_for_normalization(entry: &LedgerEntry) -> Result<(), &'static str> {
    if entry.revision < 1 {
        return Err("normalization failed: revision must be >= 1");
    }

    if entry.resulting_state.state_revision != entry.revision {
        return Err(
            "normalization failed: resulting_state.state_revision must equal entry revision",
        );
    }

    if entry.resulting_state.evidence != entry.evidence_snapshot {
        return Err(
            "normalization failed: resulting_state.evidence must exactly match evidence_snapshot",
        );
    }

    let mut seen_evidence_ids: BTreeSet<&str> = BTreeSet::new();
    for evidence in &entry.evidence_snapshot {
        if !seen_evidence_ids.insert(evidence.id.as_str()) {
            return Err("normalization failed: duplicate evidence_snapshot id");
        }
    }

    Ok(())
}

fn append_entry_field(entry: &LedgerEntry, normalized: &mut String) {
    append_quoted("entry", normalized);
    normalized.push(':');
    normalized.push('{');
    append_number_field("revision", entry.revision, normalized);
    normalized.push(',');
    append_planner_request_field("planner_request", &entry.planner_request, normalized);
    normalized.push(',');
    append_planner_response_field("planner_response", &entry.planner_response, normalized);
    normalized.push(',');
    append_harness_state_field("resulting_state", &entry.resulting_state, normalized);
    normalized.push(',');
    append_evidence_list_field("evidence_snapshot", &entry.evidence_snapshot, normalized);
    normalized.push('}');
}

fn append_planner_request_field(name: &str, request: &PlannerRequest, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("task_id", &request.task_id, normalized);
    normalized.push(',');
    append_number_field("state_revision", request.state_revision, normalized);
    normalized.push(',');
    append_string_field("planner_id", &request.planner_id, normalized);
    normalized.push(',');
    append_string_field("intent", intent_name(&request.intent), normalized);
    normalized.push(',');
    append_string_field("rationale_summary", &request.rationale_summary, normalized);
    normalized.push(',');
    append_string_field("expected_outcome", &request.expected_outcome, normalized);
    normalized.push(',');
    append_tool_call_field("tool_call", &request.tool_call, normalized);
    normalized.push(',');
    append_fallback_field("fallback", request.fallback.as_ref(), normalized);
    normalized.push('}');
}

fn append_tool_call_field(name: &str, tool_call: &ToolCall, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("name", &tool_call.name, normalized);
    normalized.push(',');
    append_json_map_field("args", &tool_call.args, normalized);
    normalized.push('}');
}

fn append_fallback_field(name: &str, fallback: Option<&Fallback>, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    match fallback {
        Some(fallback) => {
            normalized.push('{');
            append_string_field("name", &fallback.name, normalized);
            normalized.push(',');
            append_json_map_field("args", &fallback.args, normalized);
            normalized.push('}');
        }
        None => normalized.push_str("null"),
    }
}

fn append_planner_response_field(name: &str, response: &PlannerResponse, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_bool_field("accepted", response.accepted, normalized);
    normalized.push(',');
    append_number_field("state_revision", response.state_revision, normalized);
    normalized.push(',');
    append_tool_outcome_field("tool_outcome", &response.tool_outcome, normalized);
    normalized.push(',');
    append_reduced_evidence_field("reduced_evidence", &response.reduced_evidence, normalized);
    normalized.push(',');
    append_policy_feedback_field("policy_feedback", &response.policy_feedback, normalized);
    normalized.push(',');
    append_next_step_metadata_field("next_step_metadata", &response.next_step_metadata, normalized);
    normalized.push('}');
}

fn append_tool_outcome_field(name: &str, tool_outcome: &ToolOutcome, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("name", &tool_outcome.name, normalized);
    normalized.push(',');
    append_json_map_field("payload", &tool_outcome.payload, normalized);
    normalized.push('}');
}

fn append_reduced_evidence_field(
    name: &str,
    reduced_evidence: &ReducedEvidence,
    normalized: &mut String,
) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_reduced_evidence_items_field("items", &reduced_evidence.items, normalized);
    normalized.push('}');
}

fn append_reduced_evidence_items_field(
    name: &str,
    items: &[ReducedEvidenceItem],
    normalized: &mut String,
) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('[');
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            normalized.push(',');
        }
        normalized.push('{');
        append_string_field("id", &item.id, normalized);
        normalized.push(',');
        append_string_field("kind", &item.kind, normalized);
        normalized.push(',');
        append_string_field("summary", &item.summary, normalized);
        normalized.push('}');
    }
    normalized.push(']');
}

fn append_policy_feedback_field(
    name: &str,
    policy_feedback: &PolicyFeedback,
    normalized: &mut String,
) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("status_label", &policy_feedback.status_label, normalized);
    normalized.push(',');
    append_string_list_field("messages", &policy_feedback.messages, normalized);
    normalized.push('}');
}

fn append_next_step_metadata_field(
    name: &str,
    next_step_metadata: &NextStepMetadata,
    normalized: &mut String,
) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("step_label", &next_step_metadata.step_label, normalized);
    normalized.push(',');
    append_string_list_field("tags", &next_step_metadata.tags, normalized);
    normalized.push('}');
}

fn append_harness_state_field(name: &str, state: &HarnessState, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("task_id", &state.task_id, normalized);
    normalized.push(',');
    append_number_field("state_revision", state.state_revision, normalized);
    normalized.push(',');
    append_string_field("goal", &state.goal, normalized);
    normalized.push(',');
    append_string_field("status", harness_state_status_name(&state.status), normalized);
    normalized.push(',');
    append_string_field("planner_tier", planner_tier_name(&state.planner_tier), normalized);
    normalized.push(',');
    append_current_focus_field("current_focus", &state.current_focus, normalized);
    normalized.push(',');
    append_hypotheses_field("hypotheses", &state.hypotheses, normalized);
    normalized.push(',');
    append_evidence_list_field("evidence", &state.evidence, normalized);
    normalized.push(',');
    append_string_list_field("recent_actions", &state.recent_actions, normalized);
    normalized.push(',');
    append_budgets_field("budgets", &state.budgets, normalized);
    normalized.push(',');
    append_verification_status_field("verification_status", &state.verification_status, normalized);
    normalized.push('}');
}

fn append_current_focus_field(name: &str, focus: &CurrentFocus, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("path", &focus.path, normalized);
    normalized.push(',');
    append_number_field("window_start", focus.window_start, normalized);
    normalized.push(',');
    append_number_field("window_end", focus.window_end, normalized);
    normalized.push(',');
    append_number_list_field("focus_lines", &focus.focus_lines, normalized);
    normalized.push('}');
}

fn append_hypotheses_field(name: &str, hypotheses: &[Hypothesis], normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('[');
    for (index, hypothesis) in hypotheses.iter().enumerate() {
        if index > 0 {
            normalized.push(',');
        }
        normalized.push('{');
        append_string_field("id", &hypothesis.id, normalized);
        normalized.push(',');
        append_string_field("text", &hypothesis.text, normalized);
        normalized.push(',');
        append_string_field(
            "status",
            hypothesis_status_name(&hypothesis.status),
            normalized,
        );
        normalized.push('}');
    }
    normalized.push(']');
}

fn append_evidence_list_field(name: &str, evidence: &[Evidence], normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('[');
    for (index, evidence_item) in evidence.iter().enumerate() {
        if index > 0 {
            normalized.push(',');
        }
        normalized.push('{');
        append_string_field("id", &evidence_item.id, normalized);
        normalized.push(',');
        append_string_field("kind", &evidence_item.kind, normalized);
        normalized.push(',');
        append_string_field("path", &evidence_item.path, normalized);
        normalized.push(',');
        append_string_field("lines", &evidence_item.lines, normalized);
        normalized.push(',');
        append_string_field("summary", &evidence_item.summary, normalized);
        normalized.push('}');
    }
    normalized.push(']');
}

fn append_budgets_field(name: &str, budgets: &Budgets, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_number_field(
        "remaining_edit_attempts",
        budgets.remaining_edit_attempts,
        normalized,
    );
    normalized.push(',');
    append_number_field(
        "remaining_verify_attempts",
        budgets.remaining_verify_attempts,
        normalized,
    );
    normalized.push(',');
    append_number_field(
        "remaining_escalations",
        budgets.remaining_escalations,
        normalized,
    );
    normalized.push(',');
    append_number_field("max_visible_lines", budgets.max_visible_lines, normalized);
    normalized.push(',');
    append_number_field("max_search_results", budgets.max_search_results, normalized);
    normalized.push('}');
}

fn append_verification_status_field(
    name: &str,
    status: &VerificationStatus,
    normalized: &mut String,
) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    append_string_field("parse", verification_check_status_name(&status.parse), normalized);
    normalized.push(',');
    append_string_field("lint", verification_check_status_name(&status.lint), normalized);
    normalized.push(',');
    append_string_field(
        "compile",
        verification_check_status_name(&status.compile),
        normalized,
    );
    normalized.push(',');
    append_string_field("tests", verification_check_status_name(&status.tests), normalized);
    normalized.push('}');
}

fn append_json_map_field(
    name: &str,
    map: &std::collections::BTreeMap<String, Value>,
    normalized: &mut String,
) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('{');
    for (index, (key, value)) in map.iter().enumerate() {
        if index > 0 {
            normalized.push(',');
        }
        append_quoted(key, normalized);
        normalized.push(':');
        append_json_value(value, normalized);
    }
    normalized.push('}');
}

fn append_json_value(value: &Value, normalized: &mut String) {
    match value {
        Value::Null => normalized.push_str("null"),
        Value::Bool(bool_value) => append_bool(*bool_value, normalized),
        Value::Number(number) => normalized.push_str(&number.to_string()),
        Value::String(text) => append_quoted(text, normalized),
        Value::Array(values) => {
            normalized.push('[');
            for (index, nested_value) in values.iter().enumerate() {
                if index > 0 {
                    normalized.push(',');
                }
                append_json_value(nested_value, normalized);
            }
            normalized.push(']');
        }
        Value::Object(object) => {
            normalized.push('{');
            let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
            keys.sort_unstable();
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 {
                    normalized.push(',');
                }
                append_quoted(key, normalized);
                normalized.push(':');
                append_json_value(
                    object
                        .get(key)
                        .expect("key collected from object must exist during normalization"),
                    normalized,
                );
            }
            normalized.push('}');
        }
    }
}

fn append_string_list_field(name: &str, values: &[String], normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            normalized.push(',');
        }
        append_quoted(value, normalized);
    }
    normalized.push(']');
}

fn append_number_list_field(name: &str, values: &[i64], normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            normalized.push(',');
        }
        normalized.push_str(&value.to_string());
    }
    normalized.push(']');
}

fn append_string_field(name: &str, value: &str, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    append_quoted(value, normalized);
}

fn append_number_field(name: &str, value: i64, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    normalized.push_str(&value.to_string());
}

fn append_bool_field(name: &str, value: bool, normalized: &mut String) {
    append_quoted(name, normalized);
    normalized.push(':');
    append_bool(value, normalized);
}

fn append_bool(value: bool, normalized: &mut String) {
    if value {
        normalized.push_str("true");
    } else {
        normalized.push_str("false");
    }
}

fn append_quoted(value: &str, normalized: &mut String) {
    normalized.push('"');
    for ch in value.chars() {
        match ch {
            '"' => normalized.push_str("\\\""),
            '\\' => normalized.push_str("\\\\"),
            '\n' => normalized.push_str("\\n"),
            '\r' => normalized.push_str("\\r"),
            '\t' => normalized.push_str("\\t"),
            '\u{08}' => normalized.push_str("\\b"),
            '\u{0C}' => normalized.push_str("\\f"),
            c if c <= '\u{1F}' => {
                normalized.push_str("\\u");
                normalized.push(hex_digit((c as u32 >> 12) as u8));
                normalized.push(hex_digit((c as u32 >> 8) as u8));
                normalized.push(hex_digit((c as u32 >> 4) as u8));
                normalized.push(hex_digit(c as u8));
            }
            c => normalized.push(c),
        }
    }
    normalized.push('"');
}

fn hex_digit(value: u8) -> char {
    match value & 0xF {
        0..=9 => char::from(b'0' + (value & 0xF)),
        10..=15 => char::from(b'a' + ((value & 0xF) - 10)),
        _ => unreachable!("nibble conversion only handles 0..=15"),
    }
}

fn intent_name(intent: &Intent) -> &'static str {
    match intent {
        Intent::Search => "search",
        Intent::Read => "read",
        Intent::Edit => "edit",
        Intent::Verify => "verify",
        Intent::Summarize => "summarize",
        Intent::Escalate => "escalate",
        Intent::Stop => "stop",
    }
}

fn harness_state_status_name(status: &HarnessStateStatus) -> &'static str {
    match status {
        HarnessStateStatus::Active => "active",
        HarnessStateStatus::Paused => "paused",
        HarnessStateStatus::Complete => "complete",
        HarnessStateStatus::Blocked => "blocked",
    }
}

fn planner_tier_name(tier: &PlannerTier) -> &'static str {
    match tier {
        PlannerTier::LocalDefault => "local_default",
        PlannerTier::HostedEscalation => "hosted_escalation",
    }
}

fn hypothesis_status_name(status: &HypothesisStatus) -> &'static str {
    match status {
        HypothesisStatus::Active => "active",
        HypothesisStatus::Supported => "supported",
        HypothesisStatus::Rejected => "rejected",
        HypothesisStatus::Deferred => "deferred",
    }
}

fn verification_check_status_name(status: &VerificationCheckStatus) -> &'static str {
    match status {
        VerificationCheckStatus::Unknown => "unknown",
        VerificationCheckStatus::Pass => "pass",
        VerificationCheckStatus::Fail => "fail",
    }
}
