/// Byte buffer wrapper with fluent HEX conversion and inspection methods
#[derive(Debug, Clone, PartialEq, Eq, Default, Hash)]
pub struct Hex {
    pub(crate) bytes: Vec<u8>,
}

impl Hex {
    /// Creates a `Hex` instance from raw bytes
    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self { bytes: bytes.into() }
    }

    /// Returns a slice of the underlying bytes
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Consumes the wrapper and returns the owned byte vector
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// Return the byte length
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Returns `true` if the buffer contains no bytes
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

impl From<Vec<u8>> for Hex {
    fn from(bytes: Vec<u8>) -> Self {
        Self::from_bytes(bytes)
    }
}

impl From<&[u8]> for Hex {
    fn from(bytes: &[u8]) -> Self {
        Self::from_bytes(bytes)
    }
}

impl AsRef<[u8]> for Hex {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}