use nsh_hex_converter::checksum::{crc16_modbus, crc32};
use nsh_hex_converter::color::{HexColorFormat, RgbaColor, contrast_ratio, format_hex_color, parse_hex_color};
use nsh_hex_converter::dump::{HexDumpOptions, find_pattern, hexdump};
use nsh_hex_converter::net::{bytes_to_ipv4, bytes_to_uuid, uuid_to_bytes};
use nsh_hex_converter::numbers::{f32_to_bytes, inspect_f32};
use nsh_hex_converter::{Endian, Hex, LiteralFormat};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let h = Hex::from_utf8("Hello NSH!");
    println!("Hex:      {}", h.to_hex());
    println!("Base64:   {}", h.to_base64());
    println!("Rust lit: {}", h.to_literal(LiteralFormat::RustSlice));
    println!("CRC-32:   0x{:08x}", crc32(h.as_bytes()));
    println!("Modbus:   0x{:04x}", crc16_modbus(h.as_bytes()));

    let c = parse_hex_color("#ff8800")?;
    println!(
        "Color:    {} (contrast vs white: {:.2})",
        format_hex_color(c, HexColorFormat::Hex0xAarrggbb),
        contrast_ratio(c, RgbaColor::rgb(255, 255, 255))
    );

    let f32_bytes = f32_to_bytes(-42.5, Endian::Big);
    println!("f32 info: {:?}", inspect_f32(&f32_bytes, Endian::Big)?);

    let uuid_bytes = uuid_to_bytes("550e8400-e29b-41d4-a716-446655440000")?;
    println!("UUID:     {}", bytes_to_uuid(&uuid_bytes)?);
    println!("IPv4:     {}", bytes_to_ipv4(&[192, 168, 1, 1])?);

    println!("Pattern:  {:?}", find_pattern(h.as_bytes(), "4e 53 ??")?);
    println!("Hexdump:\n{}", hexdump(h.as_bytes(), &HexDumpOptions::default()));
    Ok(())
}