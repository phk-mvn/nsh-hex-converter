use core::fmt;

/// Error returned by HEX parsing, formatting, and conversion operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexError {
    /// Input is empty where at least one byte or digit is required.
    EmptyInput,
    /// Encountered a character that is not a valid hexadecimal digit.
    InvalidHexChar { ch: char, position: usize },
    /// Odd number of hexadecimal nibbles when byte alignment is required.
    OddLength { nibbles: usize },
    /// Byte length does not match the target type or format requirement.
    InvalidLength { expected: &'static str, actual: usize },
    /// Input value cannot be parsed or represented in the target format.
    InvalidFormat { context: &'static str, detail: String },
    /// Numeric value exceeds the target type bounds.
    Overflow { target: &'static str },
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "input is empty"),
            Self::InvalidHexChar { ch, position } => {
                write!(f, "invalid hex character '{ch}' at index {position}")
            }
            Self::OddLength { nibbles } => {
                write!(f, "odd number of hex nibbles ({nibbles})")
            }
            Self::InvalidLength { expected, actual } => {
                write!(f, "invalid byte length: expected {expected}, got {actual}")
            }
            Self::InvalidFormat { context, detail } => {
                write!(f, "invalid {context}: {detail}")
            }
            Self::Overflow { target } => write!(f, "value overflow for {target}"),
        }
    }
}

impl std::error::Error for HexError {}