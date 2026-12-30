use nsh_hex_converter::{
    Hex, HexCase, HexError, HexFormatOptions, LiteralFormat, OddNibbleMode, decode_flexible,
    decode_strict, encode, encode_upper, encode_with, from_literal, is_valid_hex, normalize_hex,
    swap_endian, to_literal,
};

#[test]
fn encode_and_decode_roundtrip() {
    let raw = [0xde, 0xad, 0xbe, 0xef];
    assert_eq!(encode(&raw), "deadbeef");
    assert_eq!(encode_upper(&raw), "DEADBEEF");
    assert_eq!(decode_strict("0xDEADBEEF").unwrap(), raw);
    assert_eq!(decode_strict("#deadbeef").unwrap(), raw);
}

#[test]
fn flexible_decoder_and_odd_nibbles() {
    let raw = [0xde, 0xad, 0xbe, 0xef];
    assert_eq!(
        decode_flexible("0xDE:AD-be_ef", OddNibbleMode::Reject).unwrap(),
        raw
    );
    assert_eq!(
        decode_flexible(r"\xde\xad U+be %ef", OddNibbleMode::Reject).unwrap(),
        raw
    );
    assert_eq!(
        decode_flexible("f", OddNibbleMode::PadLeft).unwrap(),
        vec![0x0f]
    );
    assert_eq!(
        decode_flexible("f", OddNibbleMode::PadRight).unwrap(),
        vec![0xf0]
    );
    assert!(matches!(
        decode_flexible("abc", OddNibbleMode::Reject),
        Err(HexError::OddLength { nibbles: 3 })
    ));
}

#[test]
fn formatting_padding_and_validation() {
    let formatted = encode_with(
        &[0xaa, 0xbb, 0xcc],
        &HexFormatOptions {
            case: HexCase::Upper,
            prefix: Some("0x".into()),
            prefix_per_byte: false,
            separator: " ".into(),
            group_size: 2,
            pad_to_bytes: Some(4),
            pad_left: true,
        },
    );
    assert_eq!(formatted, "0x00AA BBCC");
    assert!(is_valid_hex("0xdead-beef", false));
    assert!(!is_valid_hex("0xdead-beef", true));
    assert!(!is_valid_hex("   ", false));

    let norm = normalize_hex("0xde:ad:be:ef", OddNibbleMode::Reject, &Default::default()).unwrap();
    assert_eq!(norm, "deadbeef");
}

#[test]
fn endian_swap_and_fluent_hex() {
    assert_eq!(
        swap_endian(&[1, 2, 3, 4], None).unwrap(),
        vec![4, 3, 2, 1]
    );
    assert_eq!(
        swap_endian(&[1, 2, 3, 4], Some(2)).unwrap(),
        vec![2, 1, 4, 3]
    );
    assert!(swap_endian(&[1, 2, 3], Some(2)).is_err());

    let h = Hex::parse("0x11223344")
        .unwrap()
        .swap_endian(Some(2))
        .unwrap();
    assert_eq!(h.to_hex(), "22114433");
}

#[test]
fn literals_roundtrip() {
    let data = [0xde, 0xad, 0xbe, 0xef];
    let formats = [
        LiteralFormat::CArray,
        LiteralFormat::RustSlice,
        LiteralFormat::JsUint8Array,
        LiteralFormat::PythonBytes,
        LiteralFormat::EscapedString,
        LiteralFormat::UrlPercent,
    ];
    for fmt in formats {
        let lit = to_literal(&data, fmt);
        assert_eq!(from_literal(&lit).unwrap(), data, "failed for {fmt:?}: {lit}");
    }
}