use std::collections::BTreeSet;

use super::entry::LedgerEntry;

pub fn validate_entry(entry: &LedgerEntry) -> Result<(), String> {
    if entry.revision <= 0 {
        return Err(String::from("ledger revision must be sequential and start at 1"));
    }

    validate_evidence_id_consistency(&entry.evidence_snapshot)?;
    check_serialization_stability(entry)?;

    Ok(())
}

pub fn validate_revision_sequence(entries: &[LedgerEntry]) -> Result<(), String> {
    for (index, entry) in entries.iter().enumerate() {
        let expected = (index as i64) + 1;
        if entry.revision != expected {
            return Err(format!(
                "invalid ledger revision sequence at index {}: expected {}, got {}",
                index, expected, entry.revision
            ));
        }
    }

    Ok(())
}

pub fn check_serialization_stability(entry: &LedgerEntry) -> Result<(), String> {
    let first = entry.serialize_compact_json();
    let decoded = LedgerEntry::deserialize_compact_json(&first)?;
    let second = decoded.serialize_compact_json();

    if first != second {
        return Err(String::from(
            "ledger entry failed deterministic serialization stability check",
        ));
    }

    Ok(())
}

pub fn validate_evidence_id_consistency(evidence_snapshot: &str) -> Result<(), String> {
    if evidence_snapshot.is_empty() {
        return Ok(());
    }

    let mut seen = BTreeSet::new();
    let mut cursor = 0;

    while let Some(found_at) = evidence_snapshot[cursor..].find("\"id\"") {
        let start = cursor + found_at;
        let after_key = start + 4;
        let mut idx = skip_ws_bytes(evidence_snapshot.as_bytes(), after_key);

        if evidence_snapshot.as_bytes().get(idx) != Some(&b':') {
            cursor = after_key;
            continue;
        }
        idx += 1;
        idx = skip_ws_bytes(evidence_snapshot.as_bytes(), idx);

        if evidence_snapshot.as_bytes().get(idx) != Some(&b'"') {
            return Err(String::from(
                "evidence snapshot has non-string id field in deterministic ledger entry",
            ));
        }

        let (id, next_idx) = parse_json_string(evidence_snapshot.as_bytes(), idx)?;

        if !seen.insert(id.clone()) {
            return Err(format!(
                "evidence snapshot contains duplicate id in deterministic ledger entry: {}",
                id
            ));
        }

        cursor = next_idx;
    }

    Ok(())
}

fn skip_ws_bytes(bytes: &[u8], mut idx: usize) -> usize {
    while let Some(byte) = bytes.get(idx) {
        if matches!(*byte, b' ' | b'\n' | b'\r' | b'\t') {
            idx += 1;
        } else {
            break;
        }
    }
    idx
}

fn parse_json_string(bytes: &[u8], start_quote: usize) -> Result<(String, usize), String> {
    if bytes.get(start_quote) != Some(&b'"') {
        return Err(String::from("expected JSON string in evidence snapshot"));
    }

    let mut idx = start_quote + 1;
    let mut out = String::new();

    while let Some(byte) = bytes.get(idx).copied() {
        idx += 1;
        match byte {
            b'"' => return Ok((out, idx)),
            b'\\' => {
                let esc = bytes
                    .get(idx)
                    .copied()
                    .ok_or_else(|| String::from("unterminated escape in evidence snapshot"))?;
                idx += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{08}'),
                    b'f' => out.push('\u{0C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if idx + 4 > bytes.len() {
                            return Err(String::from("truncated unicode escape in evidence snapshot"));
                        }
                        let hex = std::str::from_utf8(&bytes[idx..idx + 4])
                            .map_err(|err| format!("invalid unicode escape bytes: {}", err))?;
                        let cp = u16::from_str_radix(hex, 16)
                            .map_err(|err| format!("invalid unicode escape digits: {}", err))?;
                        let ch = char::from_u32(cp as u32)
                            .ok_or_else(|| String::from("invalid unicode codepoint in evidence id"))?;
                        out.push(ch);
                        idx += 4;
                    }
                    _ => return Err(String::from("invalid escape in evidence snapshot id string")),
                }
            }
            ctrl_byte if ctrl_byte < 0x20 => {
                return Err(String::from("control character in evidence snapshot id string"));
            }
            _ => {
                let width = match byte {
                    0x00..=0x7F => 1,
                    0xC0..=0xDF => 2,
                    0xE0..=0xEF => 3,
                    0xF0..=0xF7 => 4,
                    _ => 1,
                };
                let begin = idx - 1;
                let end = begin + width;
                if end > bytes.len() {
                    return Err(String::from("truncated utf8 in evidence snapshot id"));
                }
                let text = std::str::from_utf8(&bytes[begin..end])
                    .map_err(|err| format!("invalid utf8 in evidence snapshot id: {}", err))?;
                out.push_str(text);
                idx = end;
            }
        }
    }

    Err(String::from(
        "unterminated JSON string while parsing evidence snapshot",
    ))
}
