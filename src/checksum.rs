use crate::hex::Hex;

/// Computes CRC-8/SMBUS (poly `0x07`, init `0x00`).
pub fn crc8(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in bytes {
        crc ^= b;
        for _ in 0..8 {
            crc = if (crc & 0x80) != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Computes CRC-8/MAXIM-DOW (reflected poly `0x8c`, init `0x00`).
pub fn crc8_maxim(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in bytes {
        crc ^= b;
        for _ in 0..8 {
            crc = if (crc & 0x01) != 0 {
                (crc >> 1) ^ 0x8c
            } else {
                crc >> 1
            };
        }
    }
    crc
}

/// Computes CRC-16/MODBUS (reflected poly `0xa001`, init `0xffff`).
pub fn crc16_modbus(bytes: &[u8]) -> u16 {
    let mut crc = 0xffffu16;
    for &b in bytes {
        crc ^= b as u16;
        for _ in 0..8 {
            crc = if (crc & 0x0001) != 0 {
                (crc >> 1) ^ 0xa001
            } else {
                crc >> 1
            };
        }
    }
    crc
}

/// Computes CRC-16/CCITT-FALSE (poly `0x1021`, init `0xffff`).
pub fn crc16_ccitt_false(bytes: &[u8]) -> u16 {
    crc16_msb(bytes, 0x1021, 0xffff)
}

/// Computes CRC-16/XMODEM (poly `0x1021`, init `0x0000`).
pub fn crc16_xmodem(bytes: &[u8]) -> u16 {
    crc16_msb(bytes, 0x1021, 0x0000)
}

fn crc16_msb(bytes: &[u8], poly: u16, init: u16) -> u16 {
    let mut crc = init;
    for &b in bytes {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            crc = if (crc & 0x8000) != 0 {
                (crc << 1) ^ poly
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Computes standard IEEE 802.3 CRC-32 (reflected poly `0xedb88320`).
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

/// Computes Adler-32 checksum.
pub fn adler32(bytes: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65_521;
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &b in bytes {
        s1 = (s1 + b as u32) % MOD_ADLER;
        s2 = (s2 + s1) % MOD_ADLER;
    }
    (s2 << 16) | s1
}

/// Computes 8-bit XOR checksum (longitudinal parity).
pub fn xor8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc ^ b)
}

/// Computes wrapping 8-bit byte sum.
pub fn sum8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

/// Computes Modbus ASCII LRC (two's complement of `sum8`).
pub fn lrc8(bytes: &[u8]) -> u8 {
    0u8.wrapping_sub(sum8(bytes))
}

/// Computes RFC 1071 16-bit Internet checksum (one's complement sum, inverted).
pub fn internet_checksum(bytes: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    for chunk in bytes.chunks(2) {
        let hi = (chunk[0] as u32) << 8;
        let lo = *chunk.get(1).unwrap_or(&0) as u32;
        sum += hi | lo;
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

impl Hex {
    /// Computes IEEE 802.3 CRC-32.
    pub fn crc32(&self) -> u32 {
        crc32(&self.bytes)
    }

    /// Computes CRC-16/MODBUS.
    pub fn crc16_modbus(&self) -> u16 {
        crc16_modbus(&self.bytes)
    }

    /// Computes Adler-32.
    pub fn adler32(&self) -> u32 {
        adler32(&self.bytes)
    }
}