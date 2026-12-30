use crate::bytes::Endian;
use crate::error::HexError;
use crate::hex::Hex;

/// Classification of an IEEE-754 floating-point value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatClass {
    Zero,
    Subnormal,
    Normal,
    Infinity,
    NaN,
}

/// Decomposed IEEE-754 floating-point representation.
#[derive(Debug, Clone, PartialEq)]
pub struct FloatInfo {
    pub sign: bool,
    pub biased_exponent: u32,
    pub unbiased_exponent: i32,
    pub mantissa_hex: String,
    pub class: FloatClass,
    pub value_f64: f64,
}

/// Converts an IEEE-754 binary16 bit pattern to `f32`.
pub fn f16_bits_to_f32(bits: u16) -> f32 {
    let sign = ((bits as u32) & 0x8000) << 16;
    let exp = (bits >> 10) & 0x1f;
    let mut mant = (bits & 0x03ff) as u32;

    match exp {
        0 => {
            if mant == 0 {
                f32::from_bits(sign)
            } else {
                let mut f32_exp: u32 = 113;
                while (mant & 0x0400) == 0 {
                    mant <<= 1;
                    f32_exp -= 1;
                }
                mant &= 0x03ff;
                f32::from_bits(sign | (f32_exp << 23) | (mant << 13))
            }
        }
        31 => {
            if mant == 0 {
                f32::from_bits(sign | 0x7f80_0000)
            } else {
                f32::from_bits(sign | 0x7fc0_0000 | (mant << 13))
            }
        }
        _ => {
            let f32_exp = (exp as u32 + 112) << 23;
            f32::from_bits(sign | f32_exp | (mant << 13))
        }
    }
}

/// Converts an `f32` to the nearest IEEE-754 binary16 bit pattern (round-to-nearest-even).
pub fn f32_to_f16_bits(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let mant = bits & 0x007f_ffff;

    if exp == 255 {
        return if mant == 0 {
            sign | 0x7c00
        } else {
            sign | 0x7e00 | ((mant >> 13) as u16).max(1)
        };
    }

    if exp == 0 {
        return sign;
    }

    let mut h_exp = exp - 127 + 15;
    if h_exp >= 31 {
        return sign | 0x7c00;
    }

    if h_exp <= 0 {
        if h_exp < -10 {
            return sign;
        }
        let sig = mant | 0x0080_0000;
        let shift = (14 - h_exp) as u32;
        let half = 1u32 << (shift - 1);
        let rem = sig & ((1u32 << shift) - 1);
        let mut q = (sig >> shift) as u16;
        if rem > half || (rem == half && (q & 1) == 1) {
            q += 1;
        }
        return sign | q;
    }

    let rem = mant & 0x1fff;
    let mut q = (mant >> 13) as u16;
    if rem > 0x1000 || (rem == 0x1000 && (q & 1) == 1) {
        q += 1;
        if q == 0x0400 {
            q = 0;
            h_exp += 1;
        }
    }

    if h_exp >= 31 {
        sign | 0x7c00
    } else {
        sign | ((h_exp as u16) << 10) | q
    }
}

/// Encodes an `f32` value as IEEE-754 binary16 bytes.
pub fn f16_to_bytes(value: f32, endian: Endian) -> [u8; 2] {
    let bits = f32_to_f16_bits(value);
    match endian {
        Endian::Big => bits.to_be_bytes(),
        Endian::Little => bits.to_le_bytes(),
    }
}

/// Decodes IEEE-754 binary16 bytes into an `f32`.
pub fn bytes_to_f16(bytes: &[u8], endian: Endian) -> Result<f32, HexError> {
    let arr: [u8; 2] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "2 bytes for f16",
        actual: bytes.len(),
    })?;
    let bits = match endian {
        Endian::Big => u16::from_be_bytes(arr),
        Endian::Little => u16::from_le_bytes(arr),
    };
    Ok(f16_bits_to_f32(bits))
}

/// Encodes an `f32` into 4 IEEE-754 bytes.
pub fn f32_to_bytes(value: f32, endian: Endian) -> [u8; 4] {
    match endian {
        Endian::Big => value.to_be_bytes(),
        Endian::Little => value.to_le_bytes(),
    }
}

/// Decodes 4 IEEE-754 bytes into an `f32`.
pub fn bytes_to_f32(bytes: &[u8], endian: Endian) -> Result<f32, HexError> {
    let arr: [u8; 4] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "4 bytes for f32",
        actual: bytes.len(),
    })?;
    Ok(match endian {
        Endian::Big => f32::from_be_bytes(arr),
        Endian::Little => f32::from_le_bytes(arr),
    })
}

/// Encodes an `f64` into 8 IEEE-754 bytes.
pub fn f64_to_bytes(value: f64, endian: Endian) -> [u8; 8] {
    match endian {
        Endian::Big => value.to_be_bytes(),
        Endian::Little => value.to_le_bytes(),
    }
}

/// Decodes 8 IEEE-754 bytes into an `f64`.
pub fn bytes_to_f64(bytes: &[u8], endian: Endian) -> Result<f64, HexError> {
    let arr: [u8; 8] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "8 bytes for f64",
        actual: bytes.len(),
    })?;
    Ok(match endian {
        Endian::Big => f64::from_be_bytes(arr),
        Endian::Little => f64::from_le_bytes(arr),
    })
}

/// Decomposes 2 IEEE-754 binary16 bytes into sign, exponent, mantissa, and classification.
pub fn inspect_f16(bytes: &[u8], endian: Endian) -> Result<FloatInfo, HexError> {
    let arr: [u8; 2] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "2 bytes for f16",
        actual: bytes.len(),
    })?;
    let bits = match endian {
        Endian::Big => u16::from_be_bytes(arr),
        Endian::Little => u16::from_le_bytes(arr),
    };
    let sign = (bits >> 15) != 0;
    let biased = ((bits >> 10) & 0x1f) as u32;
    let mant = bits & 0x03ff;
    let (class, unbiased) = match biased {
        0 if mant == 0 => (FloatClass::Zero, -14),
        0 => (FloatClass::Subnormal, -14),
        31 if mant == 0 => (FloatClass::Infinity, 16),
        31 => (FloatClass::NaN, 16),
        e => (FloatClass::Normal, e as i32 - 15),
    };
    Ok(FloatInfo {
        sign,
        biased_exponent: biased,
        unbiased_exponent: unbiased,
        mantissa_hex: format!("{mant:03x}"),
        class,
        value_f64: f16_bits_to_f32(bits) as f64,
    })
}

/// Decomposes 4 IEEE-754 binary32 bytes into sign, exponent, mantissa, and classification.
pub fn inspect_f32(bytes: &[u8], endian: Endian) -> Result<FloatInfo, HexError> {
    let arr: [u8; 4] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "4 bytes for f32",
        actual: bytes.len(),
    })?;
    let bits = match endian {
        Endian::Big => u32::from_be_bytes(arr),
        Endian::Little => u32::from_le_bytes(arr),
    };
    let sign = (bits >> 31) != 0;
    let biased = (bits >> 23) & 0xff;
    let mant = bits & 0x007f_ffff;
    let (class, unbiased) = match biased {
        0 if mant == 0 => (FloatClass::Zero, -126),
        0 => (FloatClass::Subnormal, -126),
        255 if mant == 0 => (FloatClass::Infinity, 128),
        255 => (FloatClass::NaN, 128),
        e => (FloatClass::Normal, e as i32 - 127),
    };
    Ok(FloatInfo {
        sign,
        biased_exponent: biased,
        unbiased_exponent: unbiased,
        mantissa_hex: format!("{mant:06x}"),
        class,
        value_f64: f32::from_bits(bits) as f64,
    })
}

/// Decomposes 8 IEEE-754 binary64 bytes into sign, exponent, mantissa, and classification.
pub fn inspect_f64(bytes: &[u8], endian: Endian) -> Result<FloatInfo, HexError> {
    let arr: [u8; 8] = bytes.try_into().map_err(|_| HexError::InvalidLength {
        expected: "8 bytes for f64",
        actual: bytes.len(),
    })?;
    let bits = match endian {
        Endian::Big => u64::from_be_bytes(arr),
        Endian::Little => u64::from_le_bytes(arr),
    };
    let sign = (bits >> 63) != 0;
    let biased = ((bits >> 52) & 0x7ff) as u32;
    let mant = bits & 0x000f_ffff_ffff_ffff;
    let (class, unbiased) = match biased {
        0 if mant == 0 => (FloatClass::Zero, -1022),
        0 => (FloatClass::Subnormal, -1022),
        2047 if mant == 0 => (FloatClass::Infinity, 1024),
        2047 => (FloatClass::NaN, 1024),
        e => (FloatClass::Normal, e as i32 - 1023),
    };
    Ok(FloatInfo {
        sign,
        biased_exponent: biased,
        unbiased_exponent: unbiased,
        mantissa_hex: format!("{mant:013x}"),
        class,
        value_f64: f64::from_bits(bits),
    })
}

impl Hex {
    /// Creates a 4-byte `Hex` buffer from an `f32`.
    pub fn from_f32(value: f32, endian: Endian) -> Self {
        Self::from_bytes(f32_to_bytes(value, endian).to_vec())
    }

    /// Creates an 8-byte `Hex` buffer from an `f64`.
    pub fn from_f64(value: f64, endian: Endian) -> Self {
        Self::from_bytes(f64_to_bytes(value, endian).to_vec())
    }

    /// Decodes the buffer as an IEEE-754 `f16` (returned as `f32`).
    pub fn to_f16(&self, endian: Endian) -> Result<f32, HexError> {
        bytes_to_f16(&self.bytes, endian)
    }

    /// Decodes the buffer as an IEEE-754 `f32`.
    pub fn to_f32(&self, endian: Endian) -> Result<f32, HexError> {
        bytes_to_f32(&self.bytes, endian)
    }

    /// Decodes the buffer as an IEEE-754 `f64`.
    pub fn to_f64(&self, endian: Endian) -> Result<f64, HexError> {
        bytes_to_f64(&self.bytes, endian)
    }
}