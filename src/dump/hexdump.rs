use crate::bytes::{OddNibbleMode, decode_flexible};
use crate::error::HexError;
use crate::hex::Hex;

/// Options controlling canonical hexdump formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexDumpOptions {
    pub bytes_per_line: usize,
    pub base_offset: u64,
    pub uppercase: bool,
    /// Visual column split every `group_size` bytes (`0` = no mid-line split).
    pub group_size: usize,
    pub show_ascii: bool,
    pub non_printable: char,
}

impl Default for HexDumpOptions {
    fn default() -> Self {
        Self {
            bytes_per_line: 16,
            base_offset: 0,
            uppercase: false,
            group_size: 8,
            show_ascii: true,
            non_printable: '.',
        }
    }
}

/// Structured representation of a single hexdump line (useful for UI rendering).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexDumpLine {
    pub offset: u64,
    pub offset_hex: String,
    pub hex_bytes: Vec<String>,
    pub hex_column: String,
    pub ascii: String,
}

/// Formats bytes into structured hexdump lines.
pub fn hexdump_lines(bytes: &[u8], opts: &HexDumpOptions) -> Vec<HexDumpLine> {
    let width = opts.bytes_per_line.max(1);
    let hex_col_width = expected_hex_col_width(width, opts.group_size);
    let mut lines = Vec::with_capacity(bytes.len().div_ceil(width));

    for (idx, chunk) in bytes.chunks(width).enumerate() {
        let offset = opts.base_offset + (idx * width) as u64;
        let offset_hex = if opts.uppercase {
            format!("{offset:08X}")
        } else {
            format!("{offset:08x}")
        };

        let mut hex_bytes = Vec::with_capacity(chunk.len());
        let mut hex_col = String::with_capacity(hex_col_width);
        let mut ascii = String::with_capacity(chunk.len());

        for (i, &b) in chunk.iter().enumerate() {
            if i > 0 {
                hex_col.push(' ');
                if opts.group_size > 0 && i % opts.group_size == 0 {
                    hex_col.push(' ');
                }
            }
            let b_str = if opts.uppercase {
                format!("{b:02X}")
            } else {
                format!("{b:02x}")
            };
            hex_col.push_str(&b_str);
            hex_bytes.push(b_str);

            if opts.show_ascii {
                ascii.push(if (0x20..=0x7e).contains(&b) {
                    b as char
                } else {
                    opts.non_printable
                });
            }
        }

        while hex_col.len() < hex_col_width {
            hex_col.push(' ');
        }

        lines.push(HexDumpLine {
            offset,
            offset_hex,
            hex_bytes,
            hex_column: hex_col,
            ascii,
        });
    }

    lines
}

/// Formats bytes as a canonical `hexdump -C` style string.
pub fn hexdump(bytes: &[u8], opts: &HexDumpOptions) -> String {
    let lines = hexdump_lines(bytes, opts);
    let mut out = String::new();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        if opts.show_ascii {
            out.push_str(&format!(
                "{}  {}  |{}|",
                line.offset_hex, line.hex_column, line.ascii
            ));
        } else {
            out.push_str(&format!("{}  {}", line.offset_hex, line.hex_column.trim_end()));
        }
    }
    out
}

/// Parses canonical `hexdump -C` or `xxd` output back into raw bytes.
pub fn undump(input: &str) -> Result<Vec<u8>, HexError> {
    let mut out = Vec::new();

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line == "*" {
            continue;
        }

        let after_offset = strip_leading_offset(line);
        let hex_section = strip_trailing_ascii(after_offset);
        if hex_section.trim().is_empty() {
            continue;
        }
        let chunk = decode_flexible(hex_section, OddNibbleMode::Reject)?;
        out.extend(chunk);
    }

    Ok(out)
}

fn expected_hex_col_width(width: usize, group_size: usize) -> usize {
    let extra_gaps = if group_size > 0 && width > group_size {
        (width - 1) / group_size
    } else {
        0
    };
    width * 2 + width.saturating_sub(1) + extra_gaps
}

fn strip_leading_offset(line: &str) -> &str {
    // Handle `00000000: ...` (`xxd` style)
    if let Some((head, tail)) = line.split_once(':') {
        let h = head.trim();
        let h_no_prefix = h.strip_prefix("0x").or_else(|| h.strip_prefix("0X")).unwrap_or(h);
        if !h_no_prefix.is_empty()
            && h_no_prefix.len() >= 4
            && h_no_prefix.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return tail.trim_start();
        }
    }

    // Handle `00000000  de ad ...` (`hexdump -C` style: >=4 hex digits followed by >=2 spaces)
    if let Some(ws_pos) = line.find(char::is_whitespace) {
        let head = &line[..ws_pos];
        let rest = &line[ws_pos..];
        if head.len() >= 4
            && head.bytes().all(|b| b.is_ascii_hexdigit())
            && (rest.starts_with("  ") || rest.starts_with('\t'))
        {
            return rest.trim_start();
        }
    }

    line
}

fn strip_trailing_ascii(section: &str) -> &str {
    let trimmed = section.trim_end();

    // Canonical `hexdump -C` ends with `|...|`
    if let Some(without_end) = trimmed.strip_suffix('|')
        && let Some(start_pipe) = without_end.rfind('|')
    {
        return without_end[..start_pipe].trim_end();
    }

    // `xxd` style separates hex groups and ASCII sidebar with 2+ spaces
    if let Some((left, right)) = trimmed.split_once("  ") {
        let right_trimmed = right.trim();
        if !right_trimmed.is_empty() && !looks_like_hex_tokens(right_trimmed) {
            return left.trim_end();
        }
    }

    trimmed
}

fn looks_like_hex_tokens(s: &str) -> bool {
    s.split_whitespace().all(|tok| {
        let clean = tok.strip_prefix("0x").or_else(|| tok.strip_prefix("0X")).unwrap_or(tok);
        !clean.is_empty()
            && clean.len().is_multiple_of(2)
            && clean.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

impl Hex {
    /// Formats the buffer as a canonical hexdump string.
    pub fn to_hexdump(&self, opts: &HexDumpOptions) -> String {
        hexdump(&self.bytes, opts)
    }

    /// Reconstructs a `Hex` buffer from `hexdump -C` or `xxd` text.
    pub fn from_hexdump(input: &str) -> Result<Self, HexError> {
        undump(input).map(Self::from_bytes)
    }
}