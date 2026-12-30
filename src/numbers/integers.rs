use crate::bytes::Endian;
use crate::error::HexError;
use crate::hex::Hex;

macro_rules! impl_int_conv {
    ($ty:ty, $to_fn:ident, $from_fn:ident, $hex_from:ident, $hex_to:ident, $size:expr, $expected:expr) => {
        /// Encodes an integer into bytes with the specified byte order.
        pub fn $to_fn(value: $ty, endian: Endian) -> [u8; $size] {
            match endian {
                Endian::Big => value.to_be_bytes(),
                Endian::Little => value.to_le_bytes(),
            }
        }

        /// Decodes an exact-width byte slice into an integer with the specified byte order.
        pub fn $from_fn(bytes: &[u8], endian: Endian) -> Result<$ty, HexError> {
            let arr: [u8; $size] = bytes.try_into().map_err(|_| HexError::InvalidLength {
                expected: $expected,
                actual: bytes.len(),
            })?;
            Ok(match endian {
                Endian::Big => <$ty>::from_be_bytes(arr),
                Endian::Little => <$ty>::from_le_bytes(arr),
            })
        }

        impl Hex {
            /// Creates a `Hex` buffer from an integer in `endian` byte order.
            pub fn $hex_from(value: $ty, endian: Endian) -> Self {
                Self::from_bytes($to_fn(value, endian).to_vec())
            }

            /// Decodes the buffer as an exact-width integer in `endian` byte order.
            pub fn $hex_to(&self, endian: Endian) -> Result<$ty, HexError> {
                $from_fn(&self.bytes, endian)
            }
        }
    };
}

impl_int_conv!(u8, u8_to_bytes, bytes_to_u8, from_u8, to_u8, 1, "1 byte for u8");
impl_int_conv!(i8, i8_to_bytes, bytes_to_i8, from_i8, to_i8, 1, "1 byte for i8");
impl_int_conv!(u16, u16_to_bytes, bytes_to_u16, from_u16, to_u16, 2, "2 bytes for u16");
impl_int_conv!(i16, i16_to_bytes, bytes_to_i16, from_i16, to_i16, 2, "2 bytes for i16");
impl_int_conv!(u32, u32_to_bytes, bytes_to_u32, from_u32, to_u32, 4, "4 bytes for u32");
impl_int_conv!(i32, i32_to_bytes, bytes_to_i32, from_i32, to_i32, 4, "4 bytes for i32");
impl_int_conv!(u64, u64_to_bytes, bytes_to_u64, from_u64, to_u64, 8, "8 bytes for u64");
impl_int_conv!(i64, i64_to_bytes, bytes_to_i64, from_i64, to_i64, 8, "8 bytes for i64");
impl_int_conv!(u128, u128_to_bytes, bytes_to_u128, from_u128, to_u128, 16, "16 bytes for u128");
impl_int_conv!(i128, i128_to_bytes, bytes_to_i128, from_i128, to_i128, 16, "16 bytes for i128");