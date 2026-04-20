use std::collections::BTreeSet;

use crate::ledger::entry::LedgerEntry;

const NORMALIZATION_VERSION: &str = "0.0.4";
const DECLARED_ENVIRONMENT: &str = "rust-std-2021";
const UNIT_SCOPE: &str = "ledger_entry";

pub fn normalize_entry(entry: &LedgerEntry) -> Result<String, &'static str> {
    validate_entry_for_normalization(entry)?;

    let entry_debug = format!("{entry:#?}");
    let escaped_entry_debug = escape_json_string(&entry_debug);

    Ok(format!(
        "{{\"normalization_version\":\"{NORMALIZATION_VERSION}\",\"declared_environment\":\"{DECLARED_ENVIRONMENT}\",\"unit_scope\":\"{UNIT_SCOPE}\",\"unit_revision\":{},\"entry_debug\":\"{}\"}}",
        entry.revision, escaped_entry_debug
    ))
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

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + (value.len() / 4));
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{0C}' => escaped.push_str("\\f"),
            c if c <= '\u{1F}' => {
                let code = c as u32;
                escaped.push_str("\\u");
                escaped.push(hex_nibble((code >> 12) as u8));
                escaped.push(hex_nibble((code >> 8) as u8));
                escaped.push(hex_nibble((code >> 4) as u8));
                escaped.push(hex_nibble(code as u8));
            }
            c => escaped.push(c),
        }
    }
    escaped
}

fn hex_nibble(value: u8) -> char {
    match value & 0x0f {
        0..=9 => (b'0' + (value & 0x0f)) as char,
        10..=15 => (b'a' + ((value & 0x0f) - 10)) as char,
        _ => unreachable!("hex_nibble only accepts a 4-bit value"),
    }
}
