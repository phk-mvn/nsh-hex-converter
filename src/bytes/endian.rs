use crate::error::HexError;
use crate::hex::Hex;

/// Byte order for numeric and word-level conversions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Endian {
    #[default]
    Big,
    Little
}

/// Reverses byte order of the entire slice or within fixed-size-words
pub fn swap_endian(bytes: &[u8], word_bytes: Option<usize>) -> Result<Vec<u8>, HexError> {
    match word_bytes {
        None => Ok(bytes.iter().copied().rev().collect()),
        Some(0) => Err(HexError::InvalidFormat {
            context: "word size",
            detail: "word_bytes must be >= 1".to_owned(),
        }),
        Some(w) => {
            if !bytes.len().is_multiple_of(w) {
                return Err(HexError::InvalidLength {
                    expected: "multiple of word_bytes",
                    actual: bytes.len(),
                });
            }
            let mut out = Vec::with_capacity(bytes.len());
            for chunk in bytes.chunks_exact(w) {
                out.extend(chunk.iter().copied().rev());
            }
            Ok(out)
        }
    }
}

impl Hex {
    /// Reverses byte order globally or per `word_bytes` chunk.
    pub fn swap_endian(&self, word_bytes: Option<usize>) -> Result<Self, HexError> {
        swap_endian(&self.bytes, word_bytes).map(Self::from_bytes)
    }
}