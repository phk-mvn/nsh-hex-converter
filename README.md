# nsh-hex-converter

Comprehensive HEX conversion, encoding, color, network, IEEE-754, bitwise, checksum, and hexdump toolkit for [Native Shell (`nsh`)](https://nsh.dev), available for both **TSX** and **Pure Rust**.

Pure Rust implementation with zero OS dependencies — works across **iOS, Android, macOS, Windows, Linux, Web (WASM), GPUI, and TUI**.

---

## Table of Contents

- [Installation](#installation)
- [Cargo Features (Rust)](#cargo-features-rust)
- [TSX Quick Start](#tsx-quick-start)
- [Pure Rust Quick Start](#pure-rust-quick-start)
- [Shared Types, Enums & Errors](#shared-types-enums--errors)
- [Complete API Reference](#complete-api-reference)
  - [1. `Hex` Chainable Buffer (TSX & Rust)](#1-hex-chainable-buffer-tsx--rust)
  - [2. `Bytes` (`bytes`) — Raw Bytes, Dialects & Endianness](#2-bytes-bytes--raw-bytes-dialects--endianness)
  - [3. `Literal` (`bytes::literal`) — Source Code & Protocol Literals](#3-literal-bytesliteral--source-code--protocol-literals)
  - [4. `TextCodec` (`text`) — UTF-8, ASCII, UTF-16, UTF-32 & Code Points](#4-textcodec-text--utf-8-ascii-utf-16-utf-32--code-points)
  - [5. `Encoding` (`encodings`) — Binary, Octal, Base32, Base58, Base64, Base85](#5-encoding-encodings--binary-octal-base32-base58-base64-base85)
  - [6. `Numbers` (`numbers`) — Integers, BigNum, IEEE-754 Floats, Varints & BCD](#6-numbers-numbers--integers-bignum-ieee-754-floats-varints--bcd)
  - [7. `Bitwise` (`bitwise`) — Bit Masks, Shifts, Rotations & Popcount](#7-bitwise-bitwise--bit-masks-shifts-rotations--popcount)
  - [8. `Color` (`color`) — Hex Colors, Color Spaces, RGB565/555 & WCAG](#8-color-color--hex-colors-color-spaces-rgb565555--wcag)
  - [9. `Net` (`net`) — UUID/GUID, MAC/EUI-64, IPv4/IPv6 & Timestamps](#9-net-net--uuidguid-maceui-64-ipv4ipv6--timestamps)
  - [10. `Dump` (`dump`) — Hexdump, Undump, Byte Diff & Pattern Scan](#10-dump-dump--hexdump-undump-byte-diff--pattern-scan)
  - [11. `Checksum` (`checksum`) — CRC-8/16/32, Adler-32, LRC & RFC 1071](#11-checksum-checksum--crc-81632-adler-32-lrc--rfc-1071)
  - [12. `Inspect` (`inspect`) — Entropy, Statistics & Format Heuristics](#12-inspect-inspect--entropy-statistics--format-heuristics)

---

## Installation

### TSX (Native Shell App)

```sh
nsh add nsh-hex-converter
```

Or selectively enable specific Rust modules via Cargo features:

```sh
nsh add nsh-hex-converter --no-default-features --features nsh,color,net
```

### Pure Rust (without `nsh-core` / QuickJS)

```sh
cargo add nsh-hex-converter --no-default-features --features full
```

Or pick only the domains you need:

```toml
[dependencies]
nsh-hex-converter = { version = "0.1", default-features = false, features = ["color", "checksum"] }
```

---

## Cargo Features (Rust)

| Feature | Default | Enables |
| :--- | :--- | :--- |
| `nsh` | Yes | `nsh-core` TSX/QuickJS/Web bindings (`#[native_module]`, `#[module]`, `#[class]`) |
| `full` | Yes | Enables all domain modules below (`text`, `encodings`, `numbers`, `bitwise`, `color`, `net`, `dump`, `checksum`, `inspect`) |
| `text` | via `full` | `text` module / TSX `TextCodec` |
| `encodings` | via `full` | `encodings` module / TSX `Encoding` |
| `numbers` | via `full` | `numbers` module / TSX `Numbers` |
| `bitwise` | via `full` | `bitwise` module / TSX `Bitwise` |
| `color` | via `full` | `color` module / TSX `Color` |
| `net` | via `full` | `net` module / TSX `Net` |
| `dump` | via `full` | `dump` module / TSX `Dump` |
| `checksum` | via `full` | `checksum` module / TSX `Checksum` |
| `inspect` | via `full` | `inspect` module / TSX `Inspect` |

> Core `bytes` (encoding, decoding, endianness, literals), `error`, and `Hex` are always available regardless of feature flags.

---

## TSX Quick Start

```tsx
import {
  Bytes,
  Literal,
  TextCodec,
  Encoding,
  Numbers,
  Bitwise,
  Color,
  Net,
  Dump,
  Checksum,
  Inspect,
  Hex,
} from "nsh-hex-converter";

const raw = Bytes.decode("0xDE:AD-be_ef");
const formatted = Bytes.normalize("deadbeef", {
  case: "upper",
  prefix: "0x",
  prefixPerByte: true,
  separator: ", ",
}); // "0xDE, 0xAD, 0xBE, 0xEF"

const h = Hex.fromUtf8("Hello NSH!");
console.log(h.toHex(), h.toBase64(), h.crc32());
h.dispose(); // or use `using h = Hex.fromUtf8("...")`

const fInfo = Numbers.inspectF32(Bytes.decode("7fc00000"), "big"); // class: "nan"
const rgba = Color.parse("#ff8800");
const uuid = Net.toUuid(Net.fromUuid("550e8400-e29b-41d4-a716-446655440000"));
const dump = Dump.format(raw);
const stats = Inspect.analyze(raw);
```

---

## Pure Rust Quick Start

```rust
use nsh_hex_converter::{Endian, Hex, LiteralFormat};
use nsh_hex_converter::checksum::{crc16_modbus, crc32};
use nsh_hex_converter::color::{contrast_ratio, parse_hex_color, RgbaColor};
use nsh_hex_converter::dump::{hexdump, HexDumpOptions};

fn main() -> Result<(), nsh_hex_converter::HexError> {
    let h = Hex::from_utf8("Hello NSH!");
    println!("hex:     {}", h.to_hex());
    println!("base64:  {}", h.to_base64());
    println!("literal: {}", h.to_literal(LiteralFormat::RustSlice));
    println!("crc32:   0x{:08x}", crc32(h.as_bytes()));
    println!("modbus:  0x{:04x}", crc16_modbus(h.as_bytes()));

    let c = parse_hex_color("#ff8800")?;
    println!("contrast: {:.2}", contrast_ratio(c, RgbaColor::rgb(255, 255, 255)));
    println!("dump:\n{}", hexdump(h.as_bytes(), &HexDumpOptions::default()));
    Ok(())
}
```

---

## Shared Types, Enums & Errors

### Rust Error Type (`HexError`)

| Variant | Meaning |
| :--- | :--- |
| `HexError::EmptyInput` | Empty input where at least one digit/byte is required |
| `HexError::InvalidHexChar { ch, position }` | Non-hex character encountered at byte offset `position` |
| `HexError::OddLength { nibbles }` | Odd nibble count when `OddNibbleMode::Reject` or strict mode is used |
| `HexError::InvalidLength { expected, actual }` | Input slice does not match required fixed/multiple byte width |
| `HexError::InvalidFormat { context, detail }` | Domain-specific parse/validation error |
| `HexError::Overflow { target }` | Value exceeds target numeric range |

> In TSX, Rust `Result<T, HexError>` throws a JS `Error` with the formatted `HexError` message.

### Enums & Options Mapping (TSX <-> Rust)

| TSX Type | Values / Fields | Rust Equivalent |
| :--- | :--- | :--- |
| `JsHexCase` | `"lower" \| "upper"` | `HexCase::{Lower, Upper}` |
| `JsOddNibbleMode` | `"reject" \| "padLeft" \| "padRight"` | `OddNibbleMode::{Reject, PadLeft, PadRight}` |
| `JsEndian` | `"big" \| "little"` | `Endian::{Big, Little}` |
| `JsLiteralFormat` | `"cArray" \| "rustSlice" \| "jsUint8Array" \| "pythonBytes" \| "escapedString" \| "urlPercent"` | `LiteralFormat::{CArray, RustSlice, JsUint8Array, PythonBytes, EscapedString, UrlPercent}` |
| `JsFloatClass` | `"zero" \| "subnormal" \| "normal" \| "infinity" \| "nan"` | `FloatClass::{Zero, Subnormal, Normal, Infinity, NaN}` |
| `JsHexColorFormat` | `"hashRgb" \| "hashRgba" \| "hashRrggbb" \| "hashRrggbbaa" \| "hex0xRrggbb" \| "hex0xAarrggbb" \| "hex0xAabbggrr"` | `HexColorFormat::{HashRgb, HashRgba, HashRrggbb, HashRrggbbaa, Hex0xRrggbb, Hex0xAarrggbb, Hex0xAabbggrr}` |
| `JsUuidVariant` | `"ncs" \| "rfc4122" \| "microsoft" \| "future"` | `UuidVariant::{Ncs, Rfc4122, Microsoft, Future}` |
| `JsMacFormat` | `"colonLower" \| "colonUpper" \| "dashLower" \| "dashUpper" \| "ciscoDotLower" \| "ciscoDotUpper" \| "compactLower" \| "compactUpper"` | `MacFormat::{...}` |
| `JsTimestampUnit` | `"seconds" \| "milliseconds" \| "microseconds" \| "nanoseconds"` | `TimestampUnit::{Seconds, Milliseconds, Microseconds, Nanoseconds}` |

#### `JsHexFormatOptions` / `HexFormatOptions`

```ts
interface JsHexFormatOptions {
  case?: "lower" | "upper" | null;    // default: "lower"
  prefix?: string | null;             // e.g. "0x", "\\x", "%"
  prefixPerByte?: boolean | null;     // true = before every byte; false = once at start
  separator?: string | null;          // e.g. " ", ":", "-"
  groupSize?: number | null;          // bytes per group before separator (default: 1)
  padToBytes?: number | null;         // zero-pad to at least N bytes
  padLeft?: boolean | null;           // true = pad left, false = pad right (default: true)
}
```

#### `JsHexDumpOptions` / `HexDumpOptions`

```ts
interface JsHexDumpOptions {
  bytesPerLine?: number | null;       // default: 16
  baseOffset?: number | null;         // default: 0
  uppercase?: boolean | null;         // default: false
  groupSize?: number | null;          // visual gap every N bytes (default: 8, 0 = off)
  showAscii?: boolean | null;         // default: true
  nonPrintable?: string | null;       // default: "."
}
```

---

## Complete API Reference

### 1. `Hex` Chainable Buffer (TSX & Rust)

`Hex` wraps a byte buffer (`Vec<u8>`) for fluent transformations. In TSX, call `.dispose()` when done (or `using` via `[Symbol.dispose]`).

#### Constructors & Static Methods

| TSX | Rust (`Hex::...`) | Description |
| :--- | :--- | :--- |
| `new Hex()` | `Hex::default()` | Empty buffer |
| `Hex.fromBytes(bytes: Uint8Array)` | `Hex::from_bytes(impl Into<Vec<u8>>)` | Create from raw bytes |
| `Hex.parse(input: string, oddMode?: JsOddNibbleMode)` | `Hex::parse(input)` / `Hex::parse_with(input, mode)` | Flexible hex decode (`0x`, `\x`, `U+`, `%`, `#`, `:`, `-`, whitespace) |
| `Hex.parseStrict(input: string)` | `Hex::parse_strict(input)` | Strict hex decode (optional single `0x`/`#` prefix, even digits) |
| `Hex.fromLiteral(input: string)` | `Hex::from_literal(input)` | Parse C, Rust, JS, Python, escaped, or URL-percent literal |
| `Hex.fromUtf8(text: string)` | `Hex::from_utf8(text)` | Encode UTF-8 string (`text` feature) |
| — | `Hex::from_utf16le(text)` / `from_utf16be(text)` | Encode UTF-16LE / UTF-16BE (`text` feature) |
| — | `Hex::from_binary(input, pad_left)` / `from_octal(input)` | Decode binary / octal (`encodings` feature) |
| `Hex.fromBase64(input: string)` | `Hex::from_base64(input)` | Decode Base64 / Base64URL (`encodings` feature) |
| — | `Hex::from_base32(input)` / `from_base58(input)` | Decode Base32 / Base58 (`encodings` feature) |
| — | `Hex::from_ascii85(input)` / `from_z85(input)` | Decode Ascii85 / Z85 (`encodings` feature) |
| `Hex.fromDecimal(decimal: string)` | `Hex::from_decimal(input)` | Arbitrary-precision unsigned decimal -> big-endian bytes (`numbers` feature) |
| — | `Hex::from_u8`..`from_i128(val, endian)`, `from_f32`, `from_f64` | Fixed-width integer / float constructors (`numbers` feature) |
| — | `Hex::from_rgba(RgbaColor)` | 4-byte RGBA buffer (`color` feature) |
| `Hex.fromUuid(input: string)` | `Hex::from_uuid(input)` | 16-byte UUID buffer (`net` feature) |
| — | `Hex::from_mac(input)`, `from_ipv4(ip)`, `from_ipv6(ip)` | Network address constructors (`net` feature) |
| — | `Hex::from_hexdump(input)` | Reconstruct bytes from `hexdump -C` / `xxd` (`dump` feature) |

#### Instance Getters & Methods

| TSX | Rust (`hex. ...`) | Description |
| :--- | :--- | :--- |
| `h.length` (getter) | `h.len()`, `h.is_empty()` | Byte length |
| `h.toBytes()` | `h.as_bytes()`, `h.into_bytes()` | Underlying raw bytes |
| `h.toHex()` / `h.toHexUpper()` | `h.to_hex()` / `h.to_hex_upper()` | Compact lowercase / uppercase hex |
| `h.format(options)` | `h.format(&HexFormatOptions)` | Custom formatted hex string |
| `h.toLiteral(style)` | `h.to_literal(LiteralFormat)` | Code / protocol literal |
| `h.swapEndian(wordBytes?)` | `h.swap_endian(Option<usize>)` | Reverse whole buffer or per `word_bytes` chunk |
| `h.toUtf8()` | `h.to_utf8()`, `to_utf8_lossy()`, `to_ascii()`, `to_ascii_printable(ch)`, `to_utf16le()`, `to_utf16be()`, `to_utf32le()`, `to_utf32be()` | Decode text (`text` feature) |
| `h.toBase64()` | `h.to_base64()`, `to_base64_url()`, `to_base32()`, `to_base58()`, `to_ascii85(framed)`, `to_z85()`, `to_binary(sep)`, `to_octal(sep)` | Encode to Base-N / binary / octal (`encodings` feature) |
| `h.toDecimal()` | `h.to_decimal()`, `to_u8`..`to_i128(endian)`, `to_f16`/`f32`/`f64(endian)` | Numeric decoding (`numbers` feature) |
| `h.xorHexKey(keyHex)` | `h.xor_repeating(key)`, `bit_not()`, `popcount()` | Bitwise operations (`bitwise` feature) |
| — | `h.to_rgba()` | Decode 3/4-byte color (`color` feature) |
| `h.toUuid()` | `h.to_uuid()`, `to_mac(MacFormat)`, `to_ipv4()`, `to_ipv6()` | Network formatting (`net` feature) |
| — | `h.to_hexdump(&HexDumpOptions)`, `h.find_pattern(pat)` | Hexdump & wildcard pattern scan (`dump` feature) |
| `h.crc32()` | `h.crc32()`, `crc16_modbus()`, `adler32()` | Checksums (`checksum` feature) |
| `h.inspect()` | `h.inspect()` | Buffer inspection & format hints (`inspect` feature) |
| `h.dispose()` / `[Symbol.dispose]()` | *(Drop)* | Free native Rust memory in TSX |

---

### 2. `Bytes` (`bytes`) — Raw Bytes, Dialects & Endianness

| TSX (`Bytes.*`) | Rust (`nsh_hex_converter::bytes::*`) | Description |
| :--- | :--- | :--- |
| `Bytes.encode(bytes: Uint8Array): string` | `encode(bytes: &[u8]) -> String` | Compact lowercase hex (`"deadbeef"`) |
| `Bytes.encodeUpper(bytes: Uint8Array): string` | `encode_upper(bytes: &[u8]) -> String` | Compact uppercase hex (`"DEADBEEF"`) |
| `Bytes.encodeWith(bytes, options): string` | `encode_with(bytes, &HexFormatOptions) -> String` | Custom prefix, case, grouping, separator, padding |
| `Bytes.decode(input: string, oddMode?): Uint8Array` | `decode_flexible(input, OddNibbleMode) -> Result<Vec<u8>, HexError>` | Strips whitespace, `:`, `-`, `_`, `,`, `;`, `{ }`, `[ ]`, `( )`, `#`, `%`, `0x`, `\x`, `U+` |
| `Bytes.decodeStrict(input: string): Uint8Array` | `decode_strict(input) -> Result<Vec<u8>, HexError>` | Only optional single `0x`/`0X`/`#` prefix and even hex digits |
| `Bytes.parseHex(input: string): Uint8Array` | `decode_flexible(input, OddNibbleMode::Reject)` | Shorthand strict-odd-length flexible decoder |
| `Bytes.isValid(input: string, strict?): boolean` | `is_valid_hex(input, strict: bool) -> bool` | Validate flexible (`strict=false`) or strict (`strict=true`) hex |
| `Bytes.normalize(input, options?, oddMode?): string` | `normalize_hex(input, odd_mode, &opts) -> Result<String, HexError>` | Parse any hex dialect and reformat cleanly |
| `Bytes.swapEndian(bytes, wordBytes?): Uint8Array` | `swap_endian(bytes, Option<usize>) -> Result<Vec<u8>, HexError>` | Reverse full buffer (`null`/`None`) or chunks of `wordBytes` |

---

### 3. `Literal` (`bytes::literal`) — Source Code & Protocol Literals

| TSX (`Literal.*`) | Rust (`nsh_hex_converter::bytes::*`) | Description |
| :--- | :--- | :--- |
| `Literal.format(bytes, style): string` | `to_literal(bytes: &[u8], LiteralFormat) -> String` | Format bytes into code/protocol literals |
| `Literal.parse(input: string): Uint8Array` | `from_literal(input: &str) -> Result<Vec<u8>, HexError>` | Parse C, Rust, JS, Python, escaped, or URL-percent literals back to bytes |

**Supported `LiteralFormat` styles:**
- `cArray` / `CArray`: `{ 0xDE, 0xAD, 0xBE, 0xEF }`
- `rustSlice` / `RustSlice`: `&[0xDE, 0xAD, 0xBE, 0xEF]`
- `jsUint8Array` / `JsUint8Array`: `new Uint8Array([0xde, 0xad, 0xbe, 0xef])`
- `pythonBytes` / `PythonBytes`: `b"\xde\xad\xbe\xef"`
- `escapedString` / `EscapedString`: `"\xde\xad\xbe\xef"`
- `urlPercent` / `UrlPercent`: `%DE%AD%BE%EF`

---

### 4. `TextCodec` (`text`) — UTF-8, ASCII, UTF-16, UTF-32 & Code Points

| TSX (`TextCodec.*`) | Rust (`nsh_hex_converter::text::*`) | Description |
| :--- | :--- | :--- |
| `TextCodec.fromUtf8(text): Uint8Array` | `utf8_to_bytes(text: &str) -> Vec<u8>` | UTF-8 string to bytes |
| `TextCodec.toUtf8(bytes): string` | `bytes_to_utf8(bytes: &[u8]) -> Result<String, HexError>` | Strict UTF-8 decode |
| `TextCodec.toUtf8Lossy(bytes): string` | `bytes_to_utf8_lossy(bytes: &[u8]) -> String` | Lossy UTF-8 decode (`U+FFFD` replacement) |
| `TextCodec.fromAscii(text): Uint8Array` | `ascii_to_bytes(text: &str) -> Result<Vec<u8>, HexError>` | Validate and encode 7-bit ASCII |
| `TextCodec.toAscii(bytes): string` | `bytes_to_ascii(bytes: &[u8]) -> Result<String, HexError>` | Strict ASCII decode (rejects `>= 0x80`) |
| `TextCodec.toAsciiPrintable(bytes, replacement?): string` | `bytes_to_ascii_printable(bytes, ch: char) -> String` | Printable `0x20..=0x7E`, replacing other bytes (default `'.'`) |
| `TextCodec.fromUtf16le(text): Uint8Array` | `utf16le_to_bytes(text)` | Encode UTF-16 Little-Endian |
| `TextCodec.toUtf16le(bytes): string` | `bytes_to_utf16le(bytes)` | Decode UTF-16 Little-Endian |
| `TextCodec.fromUtf16be(text): Uint8Array` | `utf16be_to_bytes(text)` | Encode UTF-16 Big-Endian |
| `TextCodec.toUtf16be(bytes): string` | `bytes_to_utf16be(bytes)` | Decode UTF-16 Big-Endian |
| `TextCodec.fromUtf32le(text): Uint8Array` | `utf32le_to_bytes(text)` | Encode UTF-32 Little-Endian |
| `TextCodec.toUtf32le(bytes): string` | `bytes_to_utf32le(bytes)` | Decode UTF-32 Little-Endian |
| `TextCodec.fromUtf32be(text): Uint8Array` | `utf32be_to_bytes(text)` | Encode UTF-32 Big-Endian |
| `TextCodec.toUtf32be(bytes): string` | `bytes_to_utf32be(bytes)` | Decode UTF-32 Big-Endian |
| `TextCodec.toCodePoints(text): string[]` | `text_to_code_points(text) -> Vec<String>` | Convert text to `["U+0041", "U+1F680"]` |
| `TextCodec.fromCodePoints(input): string` | `code_points_to_text(input) -> Result<String, HexError>` | Parse `U+XXXX` / `0xXXXX` / hex tokens to UTF-8 text |

---

### 5. `Encoding` (`encodings`) — Binary, Octal, Base32, Base58, Base64, Base85

| TSX (`Encoding.*`) | Rust (`nsh_hex_converter::encodings::*`) | Description |
| :--- | :--- | :--- |
| `Encoding.toBinary(bytes, separator?): string` | `encode_binary(bytes, sep)` | 8-bit-per-byte binary (`"10100101 00001111"`) |
| `Encoding.fromBinary(input, padLeft?): Uint8Array` | `decode_binary(input, pad_left)` | Strips `0b`, `_`, spaces; optional left zero-padding |
| `Encoding.toOctal(bytes, separator?): string` | `encode_octal(bytes, sep)` | 3-digit-per-byte octal (`"377 010"`) |
| `Encoding.fromOctal(input): Uint8Array` | `decode_octal(input)` | Parses delimited (`0o` supported) or packed 3-digit octal |
| `Encoding.toBase64(bytes): string` | `encode_base64(bytes)` | Standard padded Base64 |
| `Encoding.toBase64Url(bytes): string` | `encode_base64_url(bytes)` | Unpadded URL-safe Base64 |
| `Encoding.toBase64With(bytes, urlSafe, padded): string` | `encode_base64_with(bytes, url_safe, padded)` | Configurable Base64 |
| `Encoding.fromBase64(input): Uint8Array` | `decode_base64(input)` | Decode Base64 (ignores whitespace, optional `=`) |
| `Encoding.fromBase64Url(input): Uint8Array` | `decode_base64_url(input)` | Decode Base64URL |
| `Encoding.toBase32(bytes, hexAlphabet?, padded?): string` | `encode_base32(bytes)` / `encode_base32_with(bytes, Base32Variant, padded)` | RFC 4648 Standard (`A-Z2-7`) or Base32Hex (`0-9A-V`) |
| `Encoding.fromBase32(input, hexAlphabet?): Uint8Array` | `decode_base32(input)` / `decode_base32_with(input, Base32Variant)` | Case-insensitive Base32 decoder |
| `Encoding.toBase58(bytes): string` | `encode_base58(bytes)` | Bitcoin Base58 (preserves leading `0x00` as `'1'`) |
| `Encoding.fromBase58(input): Uint8Array` | `decode_base58(input)` | Decode Bitcoin Base58 |
| `Encoding.toAscii85(bytes, framed?): string` | `encode_ascii85(bytes, framed)` | Ascii85 with `z` zero compression & optional `<~...~>` |
| `Encoding.fromAscii85(input): Uint8Array` | `decode_ascii85(input)` | Decode Ascii85 |
| `Encoding.toZ85(bytes): string` | `encode_z85(bytes)` | ZeroMQ Z85 (requires length divisible by 4) |
| `Encoding.fromZ85(input): Uint8Array` | `decode_z85(input)` | Decode Z85 (requires length divisible by 5) |

---

### 6. `Numbers` (`numbers`) — Integers, BigNum, IEEE-754 Floats, Varints & BCD

> In TSX, 64-bit and 128-bit integers (`u64`, `i64`, `u128`, `i128`, ULEB128, SLEB128, ZigZag) use decimal `string` to prevent JavaScript's 53-bit `number` precision loss.

#### Fixed-Width Integers (`Endian`: `"big"` default)

| TSX (`Numbers.*`) | Rust (`nsh_hex_converter::numbers::*`) | Width |
| :--- | :--- | :--- |
| `fromU8(value: number): Uint8Array` / `toU8(bytes): number` | `u8_to_bytes` / `bytes_to_u8` | 1 byte (`0..=255`) |
| `fromI8(value: number): Uint8Array` / `toI8(bytes): number` | `i8_to_bytes` / `bytes_to_i8` | 1 byte (`-128..=127`) |
| `fromU16(val, endian?)` / `toU16(bytes, endian?)` | `u16_to_bytes` / `bytes_to_u16` | 2 bytes |
| `fromI16(val, endian?)` / `toI16(bytes, endian?)` | `i16_to_bytes` / `bytes_to_i16` | 2 bytes |
| `fromU32(val, endian?)` / `toU32(bytes, endian?)` | `u32_to_bytes` / `bytes_to_u32` | 4 bytes |
| `fromI32(val, endian?)` / `toI32(bytes, endian?)` | `i32_to_bytes` / `bytes_to_i32` | 4 bytes |
| `fromU64(dec: string, endian?)` / `toU64(bytes, endian?): string` | `u64_to_bytes` / `bytes_to_u64` | 8 bytes |
| `fromI64(dec: string, endian?)` / `toI64(bytes, endian?): string` | `i64_to_bytes` / `bytes_to_i64` | 8 bytes |
| `fromU128(dec: string, endian?)` / `toU128(bytes, endian?): string` | `u128_to_bytes` / `bytes_to_u128` | 16 bytes |
| `fromI128(dec: string, endian?)` / `toI128(bytes, endian?): string` | `i128_to_bytes` / `bytes_to_i128` | 16 bytes |

#### Arbitrary-Precision Unsigned BigNum

| TSX (`Numbers.*`) | Rust (`nsh_hex_converter::numbers::*`) | Description |
| :--- | :--- | :--- |
| `Numbers.toDecimal(bytes, endian?): string` | `bytes_to_decimal(bytes)` / `bytes_to_decimal_le(bytes)` | Arbitrary-length unsigned integer to decimal string |
| `Numbers.fromDecimal(decimal: string): Uint8Array` | `decimal_to_bytes(input)` | Arbitrary-length decimal string (supports `_` separators) to big-endian bytes |

#### IEEE-754 Floats & Bit Decomposition

| TSX (`Numbers.*`) | Rust (`nsh_hex_converter::numbers::*`) | Description |
| :--- | :--- | :--- |
| `fromF16(val, endian?)` / `toF16(bytes, endian?)` | `f16_to_bytes` / `bytes_to_f16`, `f32_to_f16_bits`, `f16_bits_to_f32` | Pure-Rust IEEE-754 binary16 (round-to-nearest-even) |
| `fromF32(val, endian?)` / `toF32(bytes, endian?)` | `f32_to_bytes` / `bytes_to_f32` | IEEE-754 binary32 |
| `fromF64(val, endian?)` / `toF64(bytes, endian?)` | `f64_to_bytes` / `bytes_to_f64` | IEEE-754 binary64 |
| `inspectF16` / `inspectF32` / `inspectF64(bytes, endian?): JsFloatInfo` | `inspect_f16` / `inspect_f32` / `inspect_f64` -> `FloatInfo` | Returns `{ sign, biasedExponent, unbiasedExponent, mantissaHex, class, value }` |

#### Varints (`ULEB128`, `SLEB128`, `ZigZag`) & `BCD`

| TSX (`Numbers.*`) | Rust (`nsh_hex_converter::numbers::*`) | Description |
| :--- | :--- | :--- |
| `encodeUleb128(dec: string): Uint8Array` | `encode_uleb128(u128) -> Vec<u8>` | Unsigned LEB128 varint |
| `decodeUleb128(bytes): { value: string, bytesConsumed: number }` | `decode_uleb128(bytes) -> Result<(u128, usize), HexError>` | Decode ULEB128 |
| `encodeSleb128(dec: string): Uint8Array` | `encode_sleb128(i128) -> Vec<u8>` | Signed LEB128 varint |
| `decodeSleb128(bytes): { value: string, bytesConsumed: number }` | `decode_sleb128(bytes) -> Result<(i128, usize), HexError>` | Decode SLEB128 |
| `zigzagEncode(dec: string): string` / `zigzagDecode(dec: string): string` | `zigzag_encode_64`/`128`, `zigzag_decode_64`/`128` | Protobuf ZigZag mapping |
| `toPackedBcd(dec)` / `fromPackedBcd(bytes)` | `decimal_to_packed_bcd` / `packed_bcd_to_decimal` | 2 decimal digits per byte (pads leading `0` nibble if odd) |
| `toUnpackedBcd(dec)` / `fromUnpackedBcd(bytes)` | `decimal_to_unpacked_bcd` / `unpacked_bcd_to_decimal` | 1 decimal digit (`0x00..=0x09`) per byte |

---

### 7. `Bitwise` (`bitwise`) — Bit Masks, Shifts, Rotations & Popcount

| TSX (`Bitwise.*`) | Rust (`nsh_hex_converter::bitwise::*`) | Description |
| :--- | :--- | :--- |
| `Bitwise.and(a, b): Uint8Array` | `bit_and(a, b)` | Equal-length bitwise AND |
| `Bitwise.or(a, b): Uint8Array` | `bit_or(a, b)` | Equal-length bitwise OR |
| `Bitwise.xor(a, b): Uint8Array` | `bit_xor(a, b)` | Equal-length bitwise XOR |
| `Bitwise.xorRepeating(data, key): Uint8Array` | `xor_repeating(data, key)` | Repeating-key XOR |
| `Bitwise.not(bytes): Uint8Array` | `bit_not(bytes)` | Bitwise NOT (`!b`) |
| `Bitwise.shiftLeft(bytes, bits): Uint8Array` | `shift_left(bytes, bits)` | Big-endian logical shift left across buffer |
| `Bitwise.shiftRight(bytes, bits): Uint8Array` | `shift_right(bytes, bits)` | Big-endian logical shift right across buffer |
| `Bitwise.rotateLeft(bytes, bits): Uint8Array` | `rotate_left(bytes, bits)` | Rotate all bits left |
| `Bitwise.rotateRight(bytes, bits): Uint8Array` | `rotate_right(bytes, bits)` | Rotate all bits right |
| `Bitwise.reverseBits(bytes, wholeBuffer?): Uint8Array` | `reverse_bits(bytes, whole_buffer)` | Reverse bits per byte (`false`) or across entire buffer (`true`) |
| `Bitwise.popcount(bytes): number` | `popcount(bytes) -> usize` | Total count of set `1` bits |

---

### 8. `Color` (`color`) — Hex Colors, Color Spaces, RGB565/555 & WCAG

**Color structs:**
- `JsRgbaColor` / `RgbaColor`: `{ r, g, b, a }` (`0..=255`)
- `JsHslColor` / `HslColor`: `{ h, s, l, a }` (`h: 0..360`, `s/l: 0..100`, `a: 0..1`)
- `JsHsvColor` / `HsvColor`: `{ h, s, v, a }` (`h: 0..360`, `s/v: 0..100`, `a: 0..1`)
- `JsCmykColor` / `CmykColor`: `{ c, m, y, k }` (`0..100`)

| TSX (`Color.*`) | Rust (`nsh_hex_converter::color::*`) | Description |
| :--- | :--- | :--- |
| `Color.parse(input: string): JsRgbaColor` | `parse_hex_color(input)` | Parses `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, `0xRRGGBB` |
| `Color.parseAs(input, format): JsRgbaColor` | `parse_hex_color_as(input, HexColorFormat)` | Explicit channel ordering (e.g. `0xAARRGGBB`, `0xAABBGGRR`) |
| `Color.format(color, format?): string` | `format_hex_color(color, HexColorFormat)` | Format to any hex color style (default `#RRGGBB`) |
| `Color.toHsl(color)` / `Color.fromHsl(hsl)` | `rgb_to_hsl` / `hsl_to_rgb` | RGB <-> HSL |
| `Color.toHsv(color)` / `Color.fromHsv(hsv)` | `rgb_to_hsv` / `hsv_to_rgb` | RGB <-> HSV |
| `Color.toCmyk(color)` / `Color.fromCmyk(cmyk)` | `rgb_to_cmyk` / `cmyk_to_rgb` | RGB <-> CMYK |
| `Color.toRgb565(color, endian?)` / `Color.fromRgb565(bytes, endian?)` | `rgb565_to_bytes`, `bytes_to_rgb565`, `rgb_to_rgb565`, `rgb565_to_rgb` | 16-bit RGB565 embedded display color |
| `Color.toRgb555(color, endian?)` / `Color.fromRgb555(bytes, endian?)` | `rgb555_to_bytes`, `bytes_to_rgb555`, `rgb_to_rgb555`, `rgb555_to_rgb` | 15-bit RGB555 color |
| `Color.luminance(color): number` | `relative_luminance(color) -> f64` | WCAG 2.1 relative luminance (`0.0..=1.0`) |
| `Color.contrastRatio(a, b): number` | `contrast_ratio(a, b) -> f64` | WCAG 2.1 contrast ratio (`1.0..=21.0`) |
| `Color.invert(color): JsRgbaColor` | `invert_color(color)` | Invert RGB channels, keep alpha |
| `Color.blend(a, b, t): JsRgbaColor` | `blend_colors(a, b, t)` | Linear interpolation (`t` clamped to `0.0..=1.0`) |

---

### 9. `Net` (`net`) — UUID/GUID, MAC/EUI-64, IPv4/IPv6 & Timestamps

| TSX (`Net.*`) | Rust (`nsh_hex_converter::net::*`) | Description |
| :--- | :--- | :--- |
| `Net.toUuid(bytes): string` | `bytes_to_uuid(bytes)` | 16 bytes -> `8-4-4-4-12` UUID |
| `Net.fromUuid(input): Uint8Array` | `uuid_to_bytes(input)` | Parses `8-4-4-4-12`, `{...}`, `urn:uuid:...`, or 32 hex digits |
| `Net.toGuidMs(bytes): string` | `bytes_to_guid_ms(bytes)` | RFC 4122 bytes -> Microsoft mixed-endian GUID string |
| `Net.fromGuidMs(input): Uint8Array` | `guid_ms_to_bytes(input)` | Microsoft mixed-endian GUID -> 16 RFC 4122 big-endian bytes |
| `Net.inspectUuid(bytes): { version, variant }` | `inspect_uuid(bytes) -> Result<UuidInfo, HexError>` | Extract UUID version (`1..=8`) and variant |
| `Net.fromMac(input): Uint8Array` | `parse_mac(input)` | Parses `aa:bb:...`, `aa-bb-...`, `aabb.ccdd.eeff` (Cisco), raw hex |
| `Net.toMac(bytes, format?): string` | `format_mac(bytes, MacFormat)` | Format 6 bytes in any MAC style (default `colonLower`) |
| `Net.macToEui64(mac, modifiedIpv6?): Uint8Array` | `mac_to_eui64(mac, modified_ipv6)` | 6-byte MAC-48 -> 8-byte EUI-64 (`modifiedIpv6` defaults to `true`) |
| `Net.eui64ToMac(eui64, modifiedIpv6?): Uint8Array` | `eui64_to_mac(eui64, modified_ipv6)` | 8-byte EUI-64 -> 6-byte MAC-48 |
| `Net.fromIpv4(ip): Uint8Array` / `Net.toIpv4(bytes): string` | `ipv4_to_bytes` / `bytes_to_ipv4` | Dotted-decimal IPv4 <-> 4 bytes |
| `Net.fromIpv6(ip): Uint8Array` / `Net.toIpv6(bytes): string` | `ipv6_to_bytes` / `bytes_to_ipv6` | Canonical RFC 5952 compressed IPv6 <-> 16 bytes |
| `Net.toIpv6Expanded(bytes): string` | `bytes_to_ipv6_expanded(bytes)` | Full `xxxx:xxxx:...:xxxx` IPv6 |
| `Net.bytesToIso8601(bytes, endian?, unit?): string` | `bytes_to_iso8601(bytes, endian, unit)` | 4-byte (`u32`) or 8-byte (`i64`) timestamp -> ISO-8601 UTC |
| `Net.iso8601ToBytes(iso, endian?, unit?): Uint8Array` | `iso8601_to_bytes(input, endian, unit)` | ISO-8601 UTC -> 8-byte (`i64`) timestamp |
| `Net.unixToIso8601(decimal, unit?): string` | `unix_to_iso8601(i64, unit)` | Unix timestamp integer -> ISO-8601 UTC |
| `Net.iso8601ToUnix(iso, unit?): string` | `iso8601_to_unix(input, unit)` | ISO-8601 UTC -> Unix timestamp integer |

---

### 10. `Dump` (`dump`) — Hexdump, Undump, Byte Diff & Pattern Scan

| TSX (`Dump.*`) | Rust (`nsh_hex_converter::dump::*`) | Description |
| :--- | :--- | :--- |
| `Dump.format(bytes, options?): string` | `hexdump(bytes, &HexDumpOptions)` | Canonical `hexdump -C` formatted text |
| `Dump.lines(bytes, options?): JsHexDumpLine[]` | `hexdump_lines(bytes, &HexDumpOptions) -> Vec<HexDumpLine>` | Structured lines (`{ offset, offsetHex, hexBytes, hexColumn, ascii }`) for UI rendering |
| `Dump.undump(input: string): Uint8Array` | `undump(input) -> Result<Vec<u8>, HexError>` | Reconstruct raw bytes from `hexdump -C` or `xxd` output |
| `Dump.diff(left, right): JsByteDiff[]` | `diff_bytes(left, right) -> Vec<ByteDiff>` | Byte-by-byte diff (`{ offset, left?, right? }`) |
| `Dump.findPattern(haystack, pattern): number[]` | `find_pattern(haystack, pattern) -> Result<Vec<usize>, HexError>` | Scan bytes for wildcard hex signatures (e.g. `"4D 5A ?? ?? 00"`) |

---

### 11. `Checksum` (`checksum`) — CRC-8/16/32, Adler-32, LRC & RFC 1071

| TSX (`Checksum.*`) | Rust (`nsh_hex_converter::checksum::*`) | Algorithm / Parameters |
| :--- | :--- | :--- |
| `Checksum.crc8(bytes): number` | `crc8(bytes) -> u8` | CRC-8/SMBUS (`poly = 0x07`) |
| `Checksum.crc8Maxim(bytes): number` | `crc8_maxim(bytes) -> u8` | CRC-8/MAXIM-DOW (reflected `0x8c`) |
| `Checksum.crc16Modbus(bytes): number` | `crc16_modbus(bytes) -> u16` | CRC-16/MODBUS (`init = 0xffff`, reflected `0xa001`) |
| `Checksum.crc16CcittFalse(bytes): number` | `crc16_ccitt_false(bytes) -> u16` | CRC-16/IBM-3740 (`poly = 0x1021`, `init = 0xffff`) |
| `Checksum.crc16Xmodem(bytes): number` | `crc16_xmodem(bytes) -> u16` | CRC-16/XMODEM (`poly = 0x1021`, `init = 0x0000`) |
| `Checksum.crc32(bytes): number` | `crc32(bytes) -> u32` | IEEE 802.3 CRC-32 (`0xedb88320`) |
| `Checksum.adler32(bytes): number` | `adler32(bytes) -> u32` | Adler-32 (`mod 65521`) |
| `Checksum.xor8(bytes): number` | `xor8(bytes) -> u8` | 8-bit XOR parity |
| `Checksum.sum8(bytes): number` | `sum8(bytes) -> u8` | Wrapping 8-bit sum |
| `Checksum.lrc8(bytes): number` | `lrc8(bytes) -> u8` | Modbus ASCII LRC (two's complement of `sum8`) |
| `Checksum.internetChecksum(bytes): number` | `internet_checksum(bytes) -> u16` | RFC 1071 16-bit one's complement checksum |

---

### 12. `Inspect` (`inspect`) — Entropy, Statistics & Format Heuristics

| TSX (`Inspect.*`) | Rust (`nsh_hex_converter::inspect::*`) | Description |
| :--- | :--- | :--- |
| `Inspect.analyze(bytes): JsHexInspection` | `inspect_bytes(bytes) -> HexInspection` | Returns `{ byteLength, bitLength, zeroBytes, printableAsciiBytes, shannonEntropy, isValidUtf8, isValidAscii, possibleFormats }` |
| `Inspect.shannonEntropy(bytes): number` | `shannon_entropy(bytes) -> f64` | Shannon entropy in bits per byte (`0.0..=8.0`) |

---

## License

MIT