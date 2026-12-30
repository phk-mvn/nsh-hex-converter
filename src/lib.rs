#![forbid(unsafe_code)]

pub mod bytes;
pub mod error;
pub mod hex;

#[cfg(feature = "nsh")]
pub mod nsh;

pub use bytes::{
    Endian, HexCase, HexFormatOptions, LiteralFormat, OddNibbleMode, decode_flexible,
    decode_strict, encode, encode_upper, encode_with, from_literal, is_valid_hex, normalize_hex,
    swap_endian, to_literal,
};
pub use error::HexError;
pub use hex::Hex;

#[cfg(feature = "nsh")]
use nsh_core::prelude::*;

#[cfg(feature = "encodings")]
pub mod encodings;
#[cfg(feature = "text")]
pub mod text;
#[cfg(feature = "bitwise")]
pub mod bitwise;
#[cfg(feature = "numbers")]
pub mod numbers;
#[cfg(feature = "color")]
pub mod color;
#[cfg(feature = "net")]
pub mod net;
#[cfg(feature = "checksum")]
pub mod checksum;
#[cfg(feature = "dump")]
pub mod dump;
#[cfg(feature = "inspect")]
pub mod inspect;

/// Native Shell exports for `nsh-hex-converter`.
#[cfg(feature = "nsh")]
#[native_module("nsh-hex-converter")]
fn native(registry: &mut Registry) {
    registry
        .module::<nsh::Bytes>()
        .module::<nsh::Literal>()
        .class::<nsh::Hex>();

    #[cfg(feature = "text")]
    registry.module::<nsh::TextCodec>();
    #[cfg(feature = "encodings")]
    registry.module::<nsh::Encoding>();
    #[cfg(feature = "numbers")]
    registry.module::<nsh::Numbers>();
    #[cfg(feature = "bitwise")]
    registry.module::<nsh::Bitwise>();
    #[cfg(feature = "color")]
    registry.module::<nsh::Color>();
    #[cfg(feature = "net")]
    registry.module::<nsh::Net>();
    #[cfg(feature = "dump")]
    registry.module::<nsh::Dump>();
    #[cfg(feature = "checksum")]
    registry.module::<nsh::Checksum>();
    #[cfg(feature = "inspect")]
    registry.module::<nsh::Inspect>();
}