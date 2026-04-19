#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerEntry {
    pub revision: i64,
    pub planner_request: String,
    pub planner_response: String,
    pub resulting_state: String,
    pub evidence_snapshot: String,
}

impl LedgerEntry {
    pub fn new(
        revision: i64,
        planner_request: impl Into<String>,
        planner_response: impl Into<String>,
        resulting_state: impl Into<String>,
        evidence_snapshot: impl Into<String>,
    ) -> Self {
        Self {
            revision,
            planner_request: planner_request.into(),
            planner_response: planner_response.into(),
            resulting_state: resulting_state.into(),
            evidence_snapshot: evidence_snapshot.into(),
        }
    }

    pub fn serialize_compact_json(&self) -> Vec<u8> {
        let mut output = String::new();
        output.push('{');
        output.push_str("\"revision\":");
        output.push_str(&self.revision.to_string());
        output.push(',');
        output.push_str("\"planner_request\":\"");
        output.push_str(&escape_json_string(&self.planner_request));
        output.push_str("\",");
        output.push_str("\"planner_response\":\"");
        output.push_str(&escape_json_string(&self.planner_response));
        output.push_str("\",");
        output.push_str("\"resulting_state\":\"");
        output.push_str(&escape_json_string(&self.resulting_state));
        output.push_str("\",");
        output.push_str("\"evidence_snapshot\":\"");
        output.push_str(&escape_json_string(&self.evidence_snapshot));
        output.push_str("\"}");
        output.into_bytes()
    }

    pub fn deserialize_compact_json(bytes: &[u8]) -> Result<Self, String> {
        let mut parser = CompactJsonParser::new(bytes);

        parser.skip_whitespace();
        parser.expect_byte(b'{')?;

        parser.expect_object_key("revision")?;
        parser.expect_byte(b':')?;
        let revision = parser.parse_i64()?;
        parser.expect_byte(b',')?;

        parser.expect_object_key("planner_request")?;
        parser.expect_byte(b':')?;
        let planner_request = parser.parse_string()?;
        parser.expect_byte(b',')?;

        parser.expect_object_key("planner_response")?;
        parser.expect_byte(b':')?;
        let planner_response = parser.parse_string()?;
        parser.expect_byte(b',')?;

        parser.expect_object_key("resulting_state")?;
        parser.expect_byte(b':')?;
        let resulting_state = parser.parse_string()?;
        parser.expect_byte(b',')?;

        parser.expect_object_key("evidence_snapshot")?;
        parser.expect_byte(b':')?;
        let evidence_snapshot = parser.parse_string()?;

        parser.expect_byte(b'}')?;
        parser.skip_whitespace();

        if !parser.is_at_end() {
            return Err(String::from("unexpected trailing bytes in ledger entry"));
        }

        Ok(Self {
            revision,
            planner_request,
            planner_response,
            resulting_state,
            evidence_snapshot,
        })
    }
}

fn escape_json_string(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());

    for ch in input.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{0C}' => escaped.push_str("\\f"),
            c if (c as u32) <= 0x1F => {
                escaped.push_str("\\u");
                escaped.push(hex_char(((c as u32) >> 12) as u8));
                escaped.push(hex_char(((c as u32) >> 8) as u8));
                escaped.push(hex_char(((c as u32) >> 4) as u8));
                escaped.push(hex_char((c as u32) as u8));
            }
            c => escaped.push(c),
        }
    }

    escaped
}

fn hex_char(nibble: u8) -> char {
    match nibble & 0x0F {
        0..=9 => (b'0' + (nibble & 0x0F)) as char,
        10..=15 => (b'a' + ((nibble & 0x0F) - 10)) as char,
        _ => unreachable!("nibble is masked to 0x0F"),
    }
}

struct CompactJsonParser<'a> {
    bytes: &'a [u8],
    idx: usize,
}

impl<'a> CompactJsonParser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, idx: 0 }
    }

    fn is_at_end(&self) -> bool {
        self.idx >= self.bytes.len()
    }

    fn skip_whitespace(&mut self) {
        while let Some(b) = self.peek_byte() {
            if matches!(b, b' ' | b'\n' | b'\r' | b'\t') {
                self.idx += 1;
            } else {
                break;
            }
        }
    }

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.idx).copied()
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), String> {
        self.skip_whitespace();
        match self.peek_byte() {
            Some(actual) if actual == expected => {
                self.idx += 1;
                Ok(())
            }
            Some(actual) => Err(format!(
                "expected byte '{}' at position {}, got '{}'",
                expected as char, self.idx, actual as char
            )),
            None => Err(format!(
                "expected byte '{}' at position {}, found end of input",
                expected as char, self.idx
            )),
        }
    }

    fn expect_object_key(&mut self, expected_key: &str) -> Result<(), String> {
        let actual = self.parse_string()?;
        if actual != expected_key {
            return Err(format!(
                "unexpected ledger entry key '{}', expected '{}'",
                actual, expected_key
            ));
        }
        Ok(())
    }

    fn parse_i64(&mut self) -> Result<i64, String> {
        self.skip_whitespace();

        let start = self.idx;

        if self.peek_byte() == Some(b'-') {
            self.idx += 1;
        }

        let digits_start = self.idx;
        while let Some(b) = self.peek_byte() {
            if b.is_ascii_digit() {
                self.idx += 1;
            } else {
                break;
            }
        }

        if self.idx == digits_start {
            return Err(format!(
                "invalid integer at position {} in ledger entry",
                start
            ));
        }

        let parsed = std::str::from_utf8(&self.bytes[start..self.idx])
            .map_err(|err| format!("invalid utf8 integer encoding: {}", err))?
            .parse::<i64>()
            .map_err(|err| format!("invalid revision integer: {}", err))?;

        Ok(parsed)
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.skip_whitespace();
        self.expect_byte(b'"')?;

        let mut output = String::new();

        while let Some(b) = self.peek_byte() {
            self.idx += 1;

            match b {
                b'"' => return Ok(output),
                b'\\' => {
                    let escaped = self
                        .peek_byte()
                        .ok_or_else(|| String::from("unterminated escape in ledger entry"))?;
                    self.idx += 1;

                    match escaped {
                        b'"' => output.push('"'),
                        b'\\' => output.push('\\'),
                        b'/' => output.push('/'),
                        b'b' => output.push('\u{08}'),
                        b'f' => output.push('\u{0C}'),
                        b'n' => output.push('\n'),
                        b'r' => output.push('\r'),
                        b't' => output.push('\t'),
                        b'u' => {
                            let codepoint = self.parse_u16_hex()?;
                            let ch = char::from_u32(codepoint as u32)
                                .ok_or_else(|| String::from("invalid unicode escape in JSON"))?;
                            output.push(ch);
                        }
                        _ => {
                            return Err(format!(
                                "invalid escape sequence '\\{}' in ledger entry",
                                escaped as char
                            ));
                        }
                    }
                }
                ctrl_byte if ctrl_byte < 0x20 => {
                    return Err(String::from("control character found in JSON string"));
                }
                _ => {
                    let width = utf8_char_width(b);
                    if width == 1 {
                        output.push(b as char);
                    } else {
                        if self.idx + (width - 1) > self.bytes.len() {
                            return Err(String::from("truncated utf8 sequence in JSON string"));
                        }
                        let start = self.idx - 1;
                        let end = self.idx + (width - 1);
                        let text = std::str::from_utf8(&self.bytes[start..end])
                            .map_err(|err| format!("invalid utf8 sequence in JSON string: {}", err))?;
                        output.push_str(text);
                        self.idx = end;
                    }
                }
            }
        }

        Err(String::from("unterminated JSON string in ledger entry"))
    }

    fn parse_u16_hex(&mut self) -> Result<u16, String> {
        if self.idx + 4 > self.bytes.len() {
            return Err(String::from("truncated unicode escape in ledger entry"));
        }

        let mut value: u16 = 0;
        for _ in 0..4 {
            let b = self.bytes[self.idx];
            self.idx += 1;
            value = (value << 4)
                | match b {
                    b'0'..=b'9' => (b - b'0') as u16,
                    b'a'..=b'f' => (b - b'a' + 10) as u16,
                    b'A'..=b'F' => (b - b'A' + 10) as u16,
                    _ => {
                        return Err(String::from(
                            "invalid hex digit in unicode escape in ledger entry",
                        ));
                    }
                };
        }

        Ok(value)
    }
}

fn utf8_char_width(first_byte: u8) -> usize {
    match first_byte {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::LedgerEntry;

    #[test]
    fn roundtrip_compact_serialization_is_stable() {
        let entry = LedgerEntry::new(
            1,
            "{\"intent\":\"edit\"}",
            "{\"accepted\":true}",
            "{\"state_revision\":1}",
            "[{\"id\":\"ev1\"}]",
        );

        let first = entry.serialize_compact_json();
        let decoded = LedgerEntry::deserialize_compact_json(&first).expect("entry should decode");
        let second = decoded.serialize_compact_json();

        assert_eq!(first, second);
    }
}
