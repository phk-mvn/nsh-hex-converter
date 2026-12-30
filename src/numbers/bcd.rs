use crate::error::HexError;

/// Encodes decimal digits into packed BCD bytes (2 digits per byte; odd counts pad a leading `0` nibble).
pub fn decimal_to_packed_bcd(decimal: &str) -> Result<Vec<u8>, HexError> {
    let digits = parse_decimal_digits(decimal)?;
    let mut padded = Vec::with_capacity(digits.len() + 1);
    if !digits.len().is_multiple_of(2) {
        padded.push(0);
    }
    padded.extend(digits);

    Ok(padded
        .chunks_exact(2)
        .map(|pair| (pair[0] << 4) | pair[1])
        .collect())
}

/// Decodes packed BCD bytes into a decimal digit string.
pub fn packed_bcd_to_decimal(bytes: &[u8]) -> Result<String, HexError> {
    if bytes.is_empty() {
        return Err(HexError::EmptyInput);
    }
    let mut out = String::with_capacity(bytes.len() * 2);
    for (idx, &b) in bytes.iter().enumerate() {
        let hi = b >> 4;
        let lo = b & 0x0f;
        if hi > 9 || lo > 9 {
            return Err(HexError::InvalidFormat {
                context: "packed BCD",
                detail: format!("invalid BCD byte 0x{b:02x} at index {idx}"),
            });
        }
        out.push(char::from(b'0' + hi));
        out.push(char::from(b'0' + lo));
    }
    Ok(out)
}

/// Encodes decimal digits into unpacked BCD bytes (1 digit per byte).
pub fn decimal_to_unpacked_bcd(decimal: &str) -> Result<Vec<u8>, HexError> {
    parse_decimal_digits(decimal)
}

/// Decodes unpacked BCD bytes (`0x00..=0x09` per byte) into a decimal digit string.
pub fn unpacked_bcd_to_decimal(bytes: &[u8]) -> Result<String, HexError> {
    if bytes.is_empty() {
        return Err(HexError::EmptyInput);
    }
    let mut out = String::with_capacity(bytes.len());
    for (idx, &b) in bytes.iter().enumerate() {
        if b > 9 {
            return Err(HexError::InvalidFormat {
                context: "unpacked BCD",
                detail: format!("invalid BCD byte 0x{b:02x} at index {idx}"),
            });
        }
        out.push(char::from(b'0' + b));
    }
    Ok(out)
}

fn parse_decimal_digits(input: &str) -> Result<Vec<u8>, HexError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(HexError::EmptyInput);
    }
    let mut digits = Vec::with_capacity(trimmed.len());
    for (idx, ch) in trimmed.char_indices() {
        if !ch.is_ascii_digit() {
            return Err(HexError::InvalidFormat {
                context: "BCD decimal",
                detail: format!("invalid digit '{ch}' at index {idx}"),
            });
        }
        digits.push(ch as u8 - b'0');
    }
    Ok(digits)
}