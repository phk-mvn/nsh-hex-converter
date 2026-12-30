use nsh_hex_converter::Hex;
use nsh_hex_converter::checksum::{
    adler32, crc8, crc8_maxim, crc16_ccitt_false, crc16_modbus, crc16_xmodem, crc32,
    internet_checksum, lrc8, sum8, xor8,
};
use nsh_hex_converter::dump::{
    ByteDiff, HexDumpOptions, diff_bytes, find_pattern, hexdump, undump,
};
use nsh_hex_converter::inspect::shannon_entropy;

#[test]
fn hexdump_undump_diff_and_pattern() {
    let sample = b"Hello Native Shell!\x00\xff";
    let dumped = hexdump(sample, &HexDumpOptions::default());
    assert!(dumped.contains("|Hello Native She|"));
    assert_eq!(undump(&dumped).unwrap(), sample);

    let xxd_style = "00000000: 4865 6c6c 6f20 776f 726c 640a            Hello world.\n";
    assert_eq!(undump(xxd_style).unwrap(), b"Hello world\n");

    let diffs = diff_bytes(&[0x01, 0x02, 0x03], &[0x01, 0xff, 0x03, 0x04]);
    assert_eq!(
        diffs,
        vec![
            ByteDiff { offset: 1, left: Some(0x02), right: Some(0xff) },
            ByteDiff { offset: 3, left: None, right: Some(0x04) },
        ]
    );

    let buf = [0x00, 0x4d, 0x5a, 0x90, 0x00, 0x4d, 0x5a, 0xff, 0x00];
    assert_eq!(find_pattern(&buf, "4D 5A ?? 00").unwrap(), vec![1, 5]);
    assert_eq!(find_pattern(&buf, "4d5aff??").unwrap(), vec![5]);
}

#[test]
fn standard_checksum_vectors() {
    let v = b"123456789";
    assert_eq!(crc8(v), 0xf4);
    assert_eq!(crc8_maxim(v), 0xa1);
    assert_eq!(crc16_modbus(v), 0x4b37);
    assert_eq!(crc16_ccitt_false(v), 0x29b1);
    assert_eq!(crc16_xmodem(v), 0x31c3);
    assert_eq!(crc32(v), 0xcbf4_3926);
    assert_eq!(adler32(v), 0x091e_01de);

    assert_eq!(xor8(&[0xaa, 0x55]), 0xff);
    assert_eq!(sum8(&[0xff, 0x02]), 0x01);
    assert_eq!(lrc8(&[0x01, 0x02]), 0xfd);

    let rfc1071 = [0x00, 0x01, 0xf2, 0x03, 0xf4, 0xf5, 0xf6, 0xf7];
    assert_eq!(internet_checksum(&rfc1071), 0x220d);
}

#[test]
fn inspect_and_entropy() {
    assert_eq!(shannon_entropy(&[0u8; 16]), 0.0);
    let uniform: Vec<u8> = (0..=255).collect();
    assert!((shannon_entropy(&uniform) - 8.0).abs() < 1e-9);

    let info = Hex::from_bytes([192, 168, 1, 1]).inspect();
    assert_eq!(info.byte_length, 4);
    assert_eq!(info.bit_length, 32);
    assert!(info.possible_formats.contains(&"IPv4 address".to_owned()));
}