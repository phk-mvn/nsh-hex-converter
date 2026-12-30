use crate::error::HexError;
use crate::hex::Hex;

#[derive(Debug, Clone, Copy)]
enum Token {
    Exact(u8),
    Wildcard,
}

/// Scans `haystack` for a hex byte pattern supporting `??` wildcards (e.g. `"4D 5A ?? ?? 00"`).
pub fn find_pattern(haystack: &[u8], pattern: &str) -> Result<Vec<usize>, HexError> {
    let tokens = parse_pattern(pattern)?;
    if tokens.is_empty() {
        return Err(HexError::EmptyInput);
    }
    if tokens.len() > haystack.len() {
        return Ok(Vec::new());
    }

    let mut matches = Vec::new();
    for offset in 0..=haystack.len() - tokens.len() {
        let matched = tokens.iter().enumerate().all(|(i, tok)| match tok {
            Token::Wildcard => true,
            Token::Exact(b) => haystack[offset + i] == *b,
        });
        if matched {
            matches.push(offset);
        }
    }
    Ok(matches)
}

fn parse_pattern(pattern: &str) -> Result<Vec<Token>, HexError> {
    let trimmed = pattern.trim();
    if trimmed.is_empty() {
        return Err(HexError::EmptyInput);
    }

    let has_delims = trimmed
        .chars()
        .any(|c| c.is_ascii_whitespace() || matches!(c, ',' | ':' | '-' | ';'));

    if has_delims {
        let mut out = Vec::new();
        for raw in trimmed.split(|c: char| c.is_ascii_whitespace() || matches!(c, ',' | ':' | '-' | ';')) {
            let t = raw.trim();
            if t.is_empty() {
                continue;
            }
            if t == "??" || t == "?" || t == "**" || t == "*" {
                out.push(Token::Wildcard);
                continue;
            }
            let hex = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
            if hex.len() != 2 {
                return Err(HexError::InvalidFormat {
                    context: "pattern token",
                    detail: format!("expected 2-digit hex byte or '??', got '{t}'"),
                });
            }
            let b = u8::from_str_radix(hex, 16).map_err(|_| HexError::InvalidFormat {
                context: "pattern token",
                detail: format!("invalid hex byte '{t}'"),
            })?;
            out.push(Token::Exact(b));
        }
        return Ok(out);
    }

    let compact = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if !compact.len().is_multiple_of(2) {
        return Err(HexError::OddLength {
            nibbles: compact.len(),
        });
    }

    let mut out = Vec::with_capacity(compact.len() / 2);
    for pair in compact.as_bytes().chunks_exact(2) {
        if pair == b"??" || pair == b"**" {
            out.push(Token::Wildcard);
            continue;
        }
        let s = std::str::from_utf8(pair).map_err(|_| HexError::InvalidFormat {
            context: "pattern",
            detail: "non-ASCII byte in pattern".to_owned(),
        })?;
        let b = u8::from_str_radix(s, 16).map_err(|_| HexError::InvalidFormat {
            context: "pattern",
            detail: format!("invalid hex byte '{s}'"),
        })?;
        out.push(Token::Exact(b));
    }
    Ok(out)
}

impl Hex {
    /// Finds all offsets matching a hex wildcard pattern (e.g. `"4D 5A ?? 00"`).
    pub fn find_pattern(&self, pattern: &str) -> Result<Vec<usize>, HexError> {
        find_pattern(&self.bytes, pattern)
    }
}