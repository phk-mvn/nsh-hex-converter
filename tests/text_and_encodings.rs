use nsh_hex_converter::encodings::{
    Base32Variant, decode_ascii85, decode_base32_with, decode_base58, decode_base64,
    decode_base64_url, decode_binary, decode_octal, decode_z85, encode_ascii85, encode_base32_with,
    encode_base58, encode_base64, encode_base64_url, encode_binary, encode_octal, encode_z85,
};
use nsh_hex_converter::text::{
    bytes_to_ascii, bytes_to_ascii_printable, bytes_to_utf8, bytes_to_utf16be, bytes_to_utf16le,
    bytes_to_utf32be, bytes_to_utf32le, code_points_to_text, text_to_code_points, utf16be_to_bytes,
    utf16le_to_bytes, utf32be_to_bytes, utf32le_to_bytes,
};

#[test]
fn unicode_and_ascii_roundtrips() {
    let s = "Hello 🚀!";
    assert_eq!(bytes_to_utf8(s.as_bytes()).unwrap(), s);

    let le16 = utf16le_to_bytes(s);
    assert_eq!(bytes_to_utf16le(&le16).unwrap(), s);
    let be16 = utf16be_to_bytes(s);
    assert_eq!(bytes_to_utf16be(&be16).unwrap(), s);

    let le32 = utf32le_to_bytes(s);
    assert_eq!(bytes_to_utf32le(&le32).unwrap(), s);
    let be32 = utf32be_to_bytes(s);
    assert_eq!(bytes_to_utf32be(&be32).unwrap(), s);

    assert_eq!(bytes_to_ascii(b"ABC").unwrap(), "ABC");
    assert!(bytes_to_ascii(&[0xff]).is_err());
    assert_eq!(bytes_to_ascii_printable(b"A\x00B\xff", '.'), "A.B.");

    let cps = text_to_code_points("A🚀");
    assert_eq!(cps, vec!["U+0041", "U+1F680"]);
    assert_eq!(code_points_to_text("U+0041 U+1F680").unwrap(), "A🚀");
}

#[test]
fn binary_and_octal_roundtrips() {
    let raw = [0b1010_0101, 0x0f];
    let bin = encode_binary(&raw, " ");
    assert_eq!(bin, "10100101 00001111");
    assert_eq!(decode_binary(&bin, false).unwrap(), raw);
    assert_eq!(decode_binary("0b101", true).unwrap(), vec![0b0000_0101]);

    let oct = encode_octal(&[0xff, 0x08], " ");
    assert_eq!(oct, "377 010");
    assert_eq!(decode_octal(&oct).unwrap(), vec![0xff, 0x08]);
}

#[test]
fn base32_58_64_85_roundtrips() {
    let raw = b"Man is distinguished!";

    let b64 = encode_base64(raw);
    assert_eq!(decode_base64(&b64).unwrap(), raw);
    let b64u = encode_base64_url(raw);
    assert_eq!(decode_base64_url(&b64u).unwrap(), raw);

    let b32 = encode_base32_with(raw, Base32Variant::Standard, true);
    assert_eq!(decode_base32_with(&b32, Base32Variant::Standard).unwrap(), raw);
    let b32h = encode_base32_with(raw, Base32Variant::Hex, false);
    assert_eq!(decode_base32_with(&b32h, Base32Variant::Hex).unwrap(), raw);

    let b58 = encode_base58(&[0, 0, 1, 2, 3, 255]);
    assert_eq!(decode_base58(&b58).unwrap(), vec![0, 0, 1, 2, 3, 255]);

    let a85 = encode_ascii85(&[0, 0, 0, 0, 1, 2, 3], true);
    assert!(a85.starts_with("<~z"));
    assert_eq!(decode_ascii85(&a85).unwrap(), vec![0, 0, 0, 0, 1, 2, 3]);

    let z85_in = [0x86, 0x4f, 0xd2, 0x6f, 0xb5, 0x59, 0xf7, 0x5b];
    let z85 = encode_z85(&z85_in).unwrap();
    assert_eq!(z85, "HelloWorld");
    assert_eq!(decode_z85(&z85).unwrap(), z85_in);
}