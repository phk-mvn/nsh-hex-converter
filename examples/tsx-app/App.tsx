import { mount, signal, Text, View } from "nsh";
import {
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

const PRESETS = [
  { label: "UTF-8", hex: "48 65 6c 6c 6f 20 4e 53 48 21" },
  { label: "IPv4", hex: "c0 a8 01 01" },
  { label: "UUID", hex: "55 0e 84 00 e2 9b 41 d4 a7 16 44 66 55 44 00 00" },
  { label: "Color", hex: "ff 88 00 ff" },
];

function App() {
  const activeIndex = signal(0);

  const preset = () => PRESETS[activeIndex()];
  const parsed = () => Hex.parse(preset().hex);

  const rawBytes = () => parsed().toBytes();
  const inspection = () => Inspect.analyze(rawBytes());
  const crc = () => `0x${Checksum.crc32(rawBytes()).toString(16).padStart(8, "0")}`;
  const dumpText = () => Dump.format(rawBytes(), { bytesPerLine: 8, groupSize: 4 });

  const extraInfo = () => {
    const b = rawBytes();
    if (b.length === 4) {
      const rgba = Color.parse(`#${Bytes.encode(b)}`);
      return `IPv4: ${Net.toIpv4(b)} | Color: rgba(${rgba.r},${rgba.g},${rgba.b},${rgba.a}) | u32 BE: ${Numbers.toU32(b, "big")}`;
    }
    if (b.length === 16) {
      return `UUID: ${Net.toUuid(b)}`;
    }
    return `UTF-8: "${TextCodec.toUtf8Lossy(b)}" | Base64: ${Encoding.toBase64(b)}`;
  };

  return (
    <View class="flex-1 pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)] p-6 gap-4 bg-background">
      <Text class="text-2xl font-bold text-foreground">nsh-hex-converter</Text>

      <View class="flex-row gap-2">
        {PRESETS.map((item, idx) => (
          <View
            onPress={() => activeIndex.set(idx)}
            role="button"
            class="rounded-(--radius) bg-primary px-3 py-2 active:bg-primary/90"
          >
            <Text class="text-sm text-primary-foreground">{item.label}</Text>
          </View>
        ))}
      </View>

      <Text class="text-sm text-foreground">{`Active: ${preset().label}`}</Text>
      <Text class="text-sm text-foreground">{`Hex: ${parsed().toHex()}`}</Text>
      <Text class="text-sm text-foreground">{`CRC-32: ${crc()} | Entropy: ${inspection().shannonEntropy.toFixed(2)}`}</Text>
      <Text class="text-sm text-foreground">{extraInfo()}</Text>
      <Text class="text-sm text-foreground">{`Rust: ${Literal.format(rawBytes(), "rustSlice")}`}</Text>
      <Text class="text-xs text-foreground">{dumpText()}</Text>
    </View>
  );
}

mount(App);