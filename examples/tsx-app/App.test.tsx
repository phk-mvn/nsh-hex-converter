import { expect, open, test } from "nsh/test";
import {
  Bitwise,
  Bytes,
  Checksum,
  Color,
  Dump,
  Encoding,
  Hex,
  Inspect,
  Literal,
  Net,
  Numbers,
  TextCodec,
} from "nsh-hex-converter";

test("Bytes and Literal modules", () => {
  const raw = Bytes.decode("0xDE:AD-be_ef");
  expect(Bytes.encode(raw)).toBe("deadbeef");
  expect(Bytes.encodeUpper(raw)).toBe("DEADBEEF");
  expect(Bytes.isValid("0xdeadbeef", false)).toBe(true);
  expect(Bytes.isValid("0xde:ad", true)).toBe(false);
  expect(
    Bytes.normalize("deadbeef", { case: "upper", separator: ":", prefix: "0x", prefixPerByte: true })
  ).toBe("0xDE:0xAD:0xBE:0xEF");
  expect(Bytes.encode(Bytes.swapEndian(raw, 2))).toBe("addeefbe");

  const rustLit = Literal.format(raw, "rustSlice");
  expect(rustLit).toBe("&[0xDE, 0xAD, 0xBE, 0xEF]");
  expect(Bytes.encode(Literal.parse(rustLit))).toBe("deadbeef");
  expect(Bytes.encode(Literal.parse(Literal.format(raw, "pythonBytes")))).toBe("deadbeef");
  expect(Bytes.encode(Literal.parse(Literal.format(raw, "urlPercent")))).toBe("deadbeef");
});

test("TextCodec and Encoding modules", () => {
  const s = "Hello 🚀!";
  expect(TextCodec.toUtf8(TextCodec.fromUtf8(s))).toBe(s);
  expect(TextCodec.toUtf16le(TextCodec.fromUtf16le(s))).toBe(s);
  expect(TextCodec.toUtf32be(TextCodec.fromUtf32be(s))).toBe(s);
  expect(TextCodec.toCodePoints("A🚀")).toEqual(["U+0041", "U+1F680"]);
  expect(TextCodec.fromCodePoints("U+0041 U+1F680")).toBe("A🚀");

  const data = TextCodec.fromUtf8("Native Shell");
  expect(TextCodec.toUtf8(Encoding.fromBase64(Encoding.toBase64(data)))).toBe("Native Shell");
  expect(TextCodec.toUtf8(Encoding.fromBase64Url(Encoding.toBase64Url(data)))).toBe("Native Shell");
  expect(TextCodec.toUtf8(Encoding.fromBase32(Encoding.toBase32(data)))).toBe("Native Shell");
  expect(TextCodec.toUtf8(Encoding.fromBase58(Encoding.toBase58(data)))).toBe("Native Shell");
  expect(TextCodec.toUtf8(Encoding.fromAscii85(Encoding.toAscii85(data, true)))).toBe("Native Shell");
  expect(Bytes.encode(Encoding.fromZ85(Encoding.toZ85(data)))).toBe(Bytes.encode(data));
  expect(Bytes.encode(Encoding.fromBinary(Encoding.toBinary(data, " ")))).toBe(Bytes.encode(data));
  expect(Bytes.encode(Encoding.fromOctal(Encoding.toOctal(data, " ")))).toBe(Bytes.encode(data));
});

test("Numbers and Bitwise modules", () => {
  expect(Numbers.toU8(Numbers.fromU8(255))).toBe(255);
  expect(Numbers.toI8(Numbers.fromI8(-128))).toBe(-128);
  expect(Numbers.toI32(Numbers.fromI32(-424242, "little"), "little")).toBe(-424242);
  expect(Numbers.toU64(Numbers.fromU64("18446744073709551615", "big"), "big")).toBe(
    "18446744073709551615"
  );
  expect(Numbers.toDecimal(Numbers.fromDecimal("340282366920938463463374607431768211456"))).toBe(
    "340282366920938463463374607431768211456"
  );

  expect(Numbers.toF16(Numbers.fromF16(1.5, "big"), "big")).toBe(1.5);
  const f32Info = Numbers.inspectF32(Bytes.decode("7fc00000"), "big");
  expect(f32Info.class).toBe("nan");

  const uleb = Numbers.encodeUleb128("624485");
  expect(Numbers.decodeUleb128(uleb)).toEqual({ value: "624485", bytesConsumed: 3 });
  expect(Numbers.zigzagDecode(Numbers.zigzagEncode("-99"))).toBe("-99");
  expect(Numbers.fromPackedBcd(Numbers.toPackedBcd("12345"))).toBe("012345");

  const a = Bytes.decode("f00f");
  const b = Bytes.decode("3c3c");
  expect(Bytes.encode(Bitwise.and(a, b))).toBe("300c");
  expect(Bytes.encode(Bitwise.xor(a, b))).toBe("cc33");
  expect(Bytes.encode(Bitwise.shiftLeft(Bytes.decode("1234"), 4))).toBe("2340");
  expect(Bitwise.popcount(Bytes.decode("ff01"))).toBe(9);
});

test("Color and Net modules", () => {
  const c = Color.parse("#f80");
  expect(c).toEqual({ r: 255, g: 136, b: 0, a: 255 });
  expect(Color.format(c, "hashRrggbb")).toBe("#ff8800");
  const argb = Color.parseAs("0x80ff00aa", "hex0xAarrggbb");
  expect(argb).toEqual({ r: 255, g: 0, b: 170, a: 128 });
  expect(Color.fromRgb565(Color.toRgb565({ r: 255, g: 255, b: 255, a: 255 }))).toEqual({
    r: 255,
    g: 255,
    b: 255,
    a: 255,
  });
  expect(Color.contrastRatio({ r: 0, g: 0, b: 0, a: 255 }, { r: 255, g: 255, b: 255, a: 255 })).toBe(21);

  const uuid = "550e8400-e29b-41d4-a716-446655440000";
  const uBytes = Net.fromUuid(uuid);
  expect(Net.toUuid(uBytes)).toBe(uuid);
  expect(Net.inspectUuid(uBytes)).toEqual({ version: 4, variant: "rfc4122" });

  expect(Net.toMac(Net.fromMac("aa:bb:cc:dd:ee:ff"), "ciscoDotUpper")).toBe("AABB.CCDD.EEFF");
  expect(Net.toIpv4(Net.fromIpv4("192.168.1.1"))).toBe("192.168.1.1");
  expect(Net.toIpv6Expanded(Net.fromIpv6("2001:db8::1"))).toBe(
    "2001:0db8:0000:0000:0000:0000:0000:0001"
  );

  const iso = "2026-12-30T08:41:00.125Z";
  expect(Net.bytesToIso8601(Net.iso8601ToBytes(iso, "big", "milliseconds"), "big", "milliseconds")).toBe(
    iso
  );
});

test("Dump, Checksum, Inspect, and Hex class", () => {
  const payload = TextCodec.fromUtf8("123456789");
  expect(Checksum.crc8(payload)).toBe(0xf4);
  expect(Checksum.crc16Modbus(payload)).toBe(0x4b37);
  expect(Checksum.crc32(payload)).toBe(0xcbf43926);
  expect(Checksum.adler32(payload)).toBe(0x091e01de);

  const dumped = Dump.format(payload);
  expect(Bytes.encode(Dump.undump(dumped))).toBe(Bytes.encode(payload));
  expect(Dump.findPattern(Bytes.decode("004d5a90004d5aff00"), "4D 5A ?? 00")).toEqual([1, 5]);

  const info = Inspect.analyze(Net.fromIpv4("192.168.1.1"));
  expect(info.possibleFormats).toContain("IPv4 address");

  const h = Hex.fromUtf8("Hello");
  expect(h.length).toBe(5);
  expect(h.toHex()).toBe("48656c6c6f");
  expect(h.toBase64()).toBe("SGVsbG8=");
  expect(h.swapEndian().toHex()).toBe("6f6c6c6548");
  h.dispose();
});

test("UI app renders and switches presets", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("Active: UTF-8");
  await app.press("IPv4");
  expect(app.texts()).toContain("Active: IPv4");
  expect(app.texts().some((t) => t.includes("192.168.1.1"))).toBe(true);
});