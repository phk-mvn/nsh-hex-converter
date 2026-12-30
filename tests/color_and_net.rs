use nsh_hex_converter::color::{
    HexColorFormat, RgbaColor, blend_colors, bytes_to_rgb555, bytes_to_rgb565, cmyk_to_rgb,
    contrast_ratio, format_hex_color, hsl_to_rgb, hsv_to_rgb, invert_color, parse_hex_color,
    parse_hex_color_as, rgb_to_cmyk, rgb_to_hsl, rgb_to_hsv, rgb555_to_bytes, rgb565_to_bytes,
};
use nsh_hex_converter::net::{
    MacFormat, TimestampUnit, UuidVariant, bytes_to_guid_ms, bytes_to_ipv4, bytes_to_ipv6,
    bytes_to_ipv6_expanded, bytes_to_iso8601, bytes_to_uuid, eui64_to_mac, format_mac,
    guid_ms_to_bytes, inspect_uuid, ipv4_to_bytes, ipv6_to_bytes, iso8601_to_bytes,
    mac_to_eui64, parse_mac, uuid_to_bytes,
};
use nsh_hex_converter::{Endian, Hex};

#[test]
fn color_parsing_spaces_and_utils() {
    let c = parse_hex_color("#f80").unwrap();
    assert_eq!(c, RgbaColor::rgb(0xff, 0x88, 0x00));
    assert_eq!(format_hex_color(c, HexColorFormat::HashRrggbb), "#ff8800");

    let argb = parse_hex_color_as("0x80ff00aa", HexColorFormat::Hex0xAarrggbb).unwrap();
    assert_eq!(argb, RgbaColor::rgba(0xff, 0x00, 0xaa, 0x80));
    assert_eq!(
        format_hex_color(argb, HexColorFormat::Hex0xAabbggrr),
        "0x80aa00ff"
    );

    let hsl = rgb_to_hsl(RgbaColor::rgb(255, 0, 0));
    assert_eq!(hsl_to_rgb(hsl), RgbaColor::rgb(255, 0, 0));

    let hsv = rgb_to_hsv(RgbaColor::rgb(0, 255, 128));
    assert_eq!(hsv_to_rgb(hsv), RgbaColor::rgb(0, 255, 128));

    let cmyk = rgb_to_cmyk(RgbaColor::rgb(64, 128, 192));
    assert_eq!(cmyk_to_rgb(cmyk), RgbaColor::rgb(64, 128, 192));

    let b565 = rgb565_to_bytes(RgbaColor::rgb(255, 255, 255), Endian::Big);
    assert_eq!(b565, [0xff, 0xff]);
    assert_eq!(
        bytes_to_rgb565(&b565, Endian::Big).unwrap(),
        RgbaColor::rgb(255, 255, 255)
    );

    let b555 = rgb555_to_bytes(RgbaColor::rgb(0, 255, 0), Endian::Little);
    assert_eq!(
        bytes_to_rgb555(&b555, Endian::Little).unwrap(),
        RgbaColor::rgb(0, 255, 0)
    );

    let bw = contrast_ratio(RgbaColor::rgb(0, 0, 0), RgbaColor::rgb(255, 255, 255));
    assert!((bw - 21.0).abs() < 0.01);
    assert_eq!(invert_color(RgbaColor::rgba(10, 20, 30, 99)), RgbaColor::rgba(245, 235, 225, 99));
    assert_eq!(
        blend_colors(RgbaColor::rgb(0, 0, 0), RgbaColor::rgb(100, 200, 50), 0.5),
        RgbaColor::rgb(50, 100, 25)
    );
    assert_eq!(Hex::from_rgba(c).to_rgba().unwrap(), c);
}

#[test]
fn uuid_mac_ip_and_timestamp() {
    let u = "550e8400-e29b-41d4-a716-446655440000";
    let u_bytes = uuid_to_bytes(u).unwrap();
    assert_eq!(bytes_to_uuid(&u_bytes).unwrap(), u);
    let info = inspect_uuid(&u_bytes).unwrap();
    assert_eq!(info.version, 4);
    assert_eq!(info.variant, UuidVariant::Rfc4122);

    let guid_str = bytes_to_guid_ms(&u_bytes).unwrap();
    assert_eq!(guid_str, "00840e55-9be2-d441-a716-446655440000");
    assert_eq!(guid_ms_to_bytes(&guid_str).unwrap(), u_bytes);

    let mac = parse_mac("aa:bb:cc:dd:ee:ff").unwrap();
    assert_eq!(format_mac(&mac, MacFormat::CiscoDotUpper).unwrap(), "AABB.CCDD.EEFF");
    let eui = mac_to_eui64(&mac, true).unwrap();
    assert_eq!(eui64_to_mac(&eui, true).unwrap(), mac);

    let v4 = ipv4_to_bytes("192.168.1.1").unwrap();
    assert_eq!(v4, [192, 168, 1, 1]);
    assert_eq!(bytes_to_ipv4(&v4).unwrap(), "192.168.1.1");

    let v6 = ipv6_to_bytes("2001:db8::1").unwrap();
    assert_eq!(bytes_to_ipv6(&v6).unwrap(), "2001:db8::1");
    assert_eq!(
        bytes_to_ipv6_expanded(&v6).unwrap(),
        "2001:0db8:0000:0000:0000:0000:0000:0001"
    );

    let iso = "2026-12-30T08:41:00.125Z";
    let ts_bytes = iso8601_to_bytes(iso, Endian::Big, TimestampUnit::Milliseconds).unwrap();
    assert_eq!(
        bytes_to_iso8601(&ts_bytes, Endian::Big, TimestampUnit::Milliseconds).unwrap(),
        iso
    );
}