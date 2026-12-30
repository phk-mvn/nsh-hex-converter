use nsh_hex_converter::bitwise::{
    bit_and, bit_not, bit_or, bit_xor, popcount, reverse_bits, rotate_left, rotate_right,
    shift_left, shift_right, xor_repeating,
};
use nsh_hex_converter::numbers::{
    FloatClass, bytes_to_decimal, bytes_to_f16, bytes_to_f32, bytes_to_f64, bytes_to_i32,
    bytes_to_u64, decode_sleb128, decode_uleb128, decimal_to_bytes, decimal_to_packed_bcd,
    decimal_to_unpacked_bcd, encode_sleb128, encode_uleb128, f16_to_bytes, f32_to_bytes,
    f64_to_bytes, i32_to_bytes, inspect_f32, packed_bcd_to_decimal, u64_to_bytes,
    unpacked_bcd_to_decimal, zigzag_decode_64, zigzag_encode_64,
};
use nsh_hex_converter::{Endian, Hex};

#[test]
fn integers_and_bignum() {
    let le = i32_to_bytes(-123_456, Endian::Little);
    assert_eq!(bytes_to_i32(&le, Endian::Little).unwrap(), -123_456);

    let be = u64_to_bytes(0x0102_0304_0506_0708, Endian::Big);
    assert_eq!(bytes_to_u64(&be, Endian::Big).unwrap(), 0x0102_0304_0506_0708);

    let big_dec = "340282366920938463463374607431768211456"; // 2^128
    let bytes = decimal_to_bytes(big_dec).unwrap();
    assert_eq!(bytes_to_decimal(&bytes), big_dec);
    assert_eq!(Hex::from_decimal("255").unwrap().to_hex(), "ff");
}

#[test]
fn ieee754_floats_and_inspect() {
    let f16_b = f16_to_bytes(1.5, Endian::Big);
    assert_eq!(f16_b, [0x3e, 0x00]);
    assert_eq!(bytes_to_f16(&f16_b, Endian::Big).unwrap(), 1.5);

    let f32_b = f32_to_bytes(-42.5, Endian::Big);
    assert_eq!(bytes_to_f32(&f32_b, Endian::Big).unwrap(), -42.5);
    let info = inspect_f32(&f32_b, Endian::Big).unwrap();
    assert!(info.sign);
    assert_eq!(info.class, FloatClass::Normal);

    let f64_b = f64_to_bytes(std::f64::consts::PI, Endian::Little);
    assert_eq!(bytes_to_f64(&f64_b, Endian::Little).unwrap(), std::f64::consts::PI);
}

#[test]
fn varint_and_bcd() {
    let u = encode_uleb128(624_485);
    assert_eq!(u, vec![0xe5, 0x8e, 0x26]);
    assert_eq!(decode_uleb128(&u).unwrap(), (624_485, 3));

    let s = encode_sleb128(-123_456);
    assert_eq!(decode_sleb128(&s).unwrap(), (-123_456, s.len()));

    let zz = zigzag_encode_64(-1);
    assert_eq!(zz, 1);
    assert_eq!(zigzag_decode_64(zz), -1);

    let packed = decimal_to_packed_bcd("123").unwrap();
    assert_eq!(packed, vec![0x01, 0x23]);
    assert_eq!(packed_bcd_to_decimal(&packed).unwrap(), "0123");

    let unpacked = decimal_to_unpacked_bcd("905").unwrap();
    assert_eq!(unpacked, vec![9, 0, 5]);
    assert_eq!(unpacked_bcd_to_decimal(&unpacked).unwrap(), "905");
}

#[test]
fn bitwise_operations() {
    assert_eq!(bit_and(&[0xf0, 0x0f], &[0x3c, 0x3c]).unwrap(), vec![0x30, 0x0c]);
    assert_eq!(bit_or(&[0xf0, 0x0f], &[0x03, 0x30]).unwrap(), vec![0xf3, 0x3f]);
    assert_eq!(bit_xor(&[0xaa, 0x55], &[0xff, 0xff]).unwrap(), vec![0x55, 0xaa]);
    assert_eq!(bit_not(&[0x00, 0xff]), vec![0xff, 0x00]);
    assert_eq!(xor_repeating(&[1, 2, 3, 4], &[0xff, 0x00]).unwrap(), vec![0xfe, 2, 0xfc, 4]);

    assert_eq!(shift_left(&[0x12, 0x34], 4), vec![0x23, 0x40]);
    assert_eq!(shift_right(&[0x12, 0x34], 4), vec![0x01, 0x23]);
    assert_eq!(rotate_left(&[0x81, 0x00], 1), vec![0x02, 0x01]);
    assert_eq!(rotate_right(&[0x02, 0x01], 1), vec![0x81, 0x00]);
    assert_eq!(reverse_bits(&[0x01, 0x80], true), vec![0x01, 0x80]);
    assert_eq!(popcount(&[0xff, 0x01]), 9);
}