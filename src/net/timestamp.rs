use crate::bytes::Endian;
use crate::error::HexError;

/// Resolution of a Unix timestamp value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimestampUnit {
    #[default]
    Seconds,
    Milliseconds,
    Microseconds,
    Nanoseconds,
}

/// Converts a Unix timestamp in the specified unit to an ISO-8601 UTC string.
pub fn unix_to_iso8601(value: i64, unit: TimestampUnit) -> Result<String, HexError> {
    let (secs, nanos) = match unit {
        TimestampUnit::Seconds => (value, 0u32),
        TimestampUnit::Milliseconds => split_subsec(value, 1_000, 1_000_000),
        TimestampUnit::Microseconds => split_subsec(value, 1_000_000, 1_000),
        TimestampUnit::Nanoseconds => split_subsec(value, 1_000_000_000, 1),
    };

    let days = secs.div_euclid(86_400);
    let sec_of_day = secs.rem_euclid(86_400) as u32;
    let hour = sec_of_day / 3_600;
    let minute = (sec_of_day % 3_600) / 60;
    let second = sec_of_day % 60;

    let (year, month, day) = civil_from_days(days);
    let year_fmt = if year < 0 {
        format!("-{:04}", year.unsigned_abs())
    } else {
        format!("{year:04}")
    };

    let base = format!("{year_fmt}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}");
    Ok(match unit {
        TimestampUnit::Seconds => format!("{base}Z"),
        TimestampUnit::Milliseconds => format!("{base}.{:03}Z", nanos / 1_000_000),
        TimestampUnit::Microseconds => format!("{base}.{:06}Z", nanos / 1_000),
        TimestampUnit::Nanoseconds => format!("{base}.{nanos:09}Z"),
    })
}

/// Parses an ISO-8601 UTC timestamp (`YYYY-MM-DDTHH:MM:SS[.fff]Z`) into a Unix timestamp.
pub fn iso8601_to_unix(input: &str, unit: TimestampUnit) -> Result<i64, HexError> {
    let s = input.trim();
    let body = s.strip_suffix('Z').or_else(|| s.strip_suffix('z')).ok_or_else(|| {
        HexError::InvalidFormat {
            context: "ISO-8601 UTC",
            detail: "expected trailing 'Z'".to_owned(),
        }
    })?;

    let (date_part, time_part) = body.split_once('T').or_else(|| body.split_once('t')).ok_or_else(|| {
        HexError::InvalidFormat {
            context: "ISO-8601 UTC",
            detail: "missing 'T' date-time separator".to_owned(),
        }
    })?;

    let (year, month, day) = parse_date(date_part)?;
    let (hms_part, frac_nanos) = match time_part.split_once('.') {
        Some((hms, frac)) => (hms, parse_frac_nanos(frac)?),
        None => (time_part, 0u32),
    };
    let (hour, minute, second) = parse_hms(hms_part)?;

    let days = days_from_civil(year, month, day);
    let total_secs = days
        .checked_mul(86_400)
        .and_then(|d| d.checked_add((hour * 3_600 + minute * 60 + second) as i64))
        .ok_or(HexError::Overflow { target: "Unix seconds" })?;

    match unit {
        TimestampUnit::Seconds => Ok(total_secs),
        TimestampUnit::Milliseconds => total_secs
            .checked_mul(1_000)
            .and_then(|v| v.checked_add((frac_nanos / 1_000_000) as i64))
            .ok_or(HexError::Overflow { target: "Unix millis" }),
        TimestampUnit::Microseconds => total_secs
            .checked_mul(1_000_000)
            .and_then(|v| v.checked_add((frac_nanos / 1_000) as i64))
            .ok_or(HexError::Overflow { target: "Unix micros" }),
        TimestampUnit::Nanoseconds => total_secs
            .checked_mul(1_000_000_000)
            .and_then(|v| v.checked_add(frac_nanos as i64))
            .ok_or(HexError::Overflow { target: "Unix nanos" }),
    }
}

/// Decodes 4-byte (`u32`) or 8-byte (`i64`) timestamp bytes into an ISO-8601 UTC string.
pub fn bytes_to_iso8601(
    bytes: &[u8],
    endian: Endian,
    unit: TimestampUnit,
) -> Result<String, HexError> {
    let val: i64 = match bytes.len() {
        4 => {
            let arr: [u8; 4] = bytes.try_into().unwrap();
            let v = match endian {
                Endian::Big => u32::from_be_bytes(arr),
                Endian::Little => u32::from_le_bytes(arr),
            };
            v as i64
        }
        8 => {
            let arr: [u8; 8] = bytes.try_into().unwrap();
            match endian {
                Endian::Big => i64::from_be_bytes(arr),
                Endian::Little => i64::from_le_bytes(arr),
            }
        }
        actual => {
            return Err(HexError::InvalidLength {
                expected: "4 or 8 bytes for Unix timestamp",
                actual,
            });
        }
    };
    unix_to_iso8601(val, unit)
}

/// Encodes an ISO-8601 UTC string into 8-byte (`i64`) timestamp bytes.
pub fn iso8601_to_bytes(
    input: &str,
    endian: Endian,
    unit: TimestampUnit,
) -> Result<[u8; 8], HexError> {
    let ts = iso8601_to_unix(input, unit)?;
    Ok(match endian {
        Endian::Big => ts.to_be_bytes(),
        Endian::Little => ts.to_le_bytes(),
    })
}

fn split_subsec(value: i64, scale: i64, nano_mul: i64) -> (i64, u32) {
    let secs = value.div_euclid(scale);
    let rem = value.rem_euclid(scale);
    (secs, (rem * nano_mul) as u32)
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m, d)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m64 = month as u64;
    let d64 = day as u64;
    let doy = (153 * (if m64 > 2 { m64 - 3 } else { m64 + 9 }) + 2) / 5 + d64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

fn parse_date(s: &str) -> Result<(i64, u32, u32), HexError> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return Err(HexError::InvalidFormat {
            context: "ISO-8601 date",
            detail: format!("invalid date '{s}'"),
        });
    }
    let y: i64 = parts[0].parse().map_err(|_| HexError::InvalidFormat {
        context: "ISO-8601 year",
        detail: parts[0].to_owned(),
    })?;
    let m: u32 = parts[1].parse().map_err(|_| HexError::InvalidFormat {
        context: "ISO-8601 month",
        detail: parts[1].to_owned(),
    })?;
    let d: u32 = parts[2].parse().map_err(|_| HexError::InvalidFormat {
        context: "ISO-8601 day",
        detail: parts[2].to_owned(),
    })?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(HexError::InvalidFormat {
            context: "ISO-8601 date",
            detail: format!("out-of-range date '{s}'"),
        });
    }
    Ok((y, m, d))
}

fn parse_hms(s: &str) -> Result<(u32, u32, u32), HexError> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return Err(HexError::InvalidFormat {
            context: "ISO-8601 time",
            detail: format!("invalid time '{s}'"),
        });
    }
    let h: u32 = parts[0].parse().map_err(|_| HexError::InvalidFormat {
        context: "ISO-8601 hour",
        detail: parts[0].to_owned(),
    })?;
    let m: u32 = parts[1].parse().map_err(|_| HexError::InvalidFormat {
        context: "ISO-8601 minute",
        detail: parts[1].to_owned(),
    })?;
    let sec: u32 = parts[2].parse().map_err(|_| HexError::InvalidFormat {
        context: "ISO-8601 second",
        detail: parts[2].to_owned(),
    })?;
    if h > 23 || m > 59 || sec > 59 {
        return Err(HexError::InvalidFormat {
            context: "ISO-8601 time",
            detail: format!("out-of-range time '{s}'"),
        });
    }
    Ok((h, m, sec))
}

fn parse_frac_nanos(frac: &str) -> Result<u32, HexError> {
    if frac.is_empty() || frac.len() > 9 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(HexError::InvalidFormat {
            context: "ISO-8601 fraction",
            detail: format!("invalid fractional seconds '{frac}'"),
        });
    }
    let mut padded = frac.to_owned();
    while padded.len() < 9 {
        padded.push('0');
    }
    padded.parse::<u32>().map_err(|_| HexError::InvalidFormat {
        context: "ISO-8601 fraction",
        detail: frac.to_owned(),
    })
}