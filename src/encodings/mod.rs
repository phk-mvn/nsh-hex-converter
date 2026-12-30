pub mod base32;
pub mod base58;
pub mod base64;
pub mod base85;
pub mod radix;

pub use base32::{
    Base32Variant, decode_base32, decode_base32_with, encode_base32, encode_base32_with,
};
pub use base58::{decode_base58, encode_base58};
pub use base64::{
    decode_base64, decode_base64_url, encode_base64, encode_base64_url, encode_base64_with,
};
pub use base85::{decode_ascii85, decode_z85, encode_ascii85, encode_z85};
pub use radix::{decode_binary, decode_octal, encode_binary, encode_octal};