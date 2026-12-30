use nsh_core::prelude::*;

use crate::net::{
    bytes_to_guid_ms, bytes_to_ipv4, bytes_to_ipv6, bytes_to_ipv6_expanded, bytes_to_iso8601,
    bytes_to_uuid, eui64_to_mac, format_mac, guid_ms_to_bytes, inspect_uuid, ipv4_to_bytes,
    ipv6_to_bytes, iso8601_to_bytes, iso8601_to_unix, mac_to_eui64, parse_mac, unix_to_iso8601,
    uuid_to_bytes,
};
use crate::nsh::types::{JsEndian, JsMacFormat, JsTimestampUnit, JsUuidInfo};

/// UUID/GUID, MAC/EUI-64, IPv4/IPv6, and Unix timestamp conversions.
#[module]
pub struct Net;

#[module]
impl Net {
    /// Formats 16 big-endian bytes as a standard hyphenated UUID.
    pub fn to_uuid(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_uuid(&bytes).map_err(|e| e.to_string())
    }

    /// Parses a UUID string into 16 big-endian bytes.
    pub fn from_uuid(input: String) -> Result<Vec<u8>, String> {
        uuid_to_bytes(&input)
            .map(|a| a.to_vec())
            .map_err(|e| e.to_string())
    }

    /// Formats 16 RFC 4122 bytes using Microsoft mixed-endian GUID ordering.
    pub fn to_guid_ms(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_guid_ms(&bytes).map_err(|e| e.to_string())
    }

    /// Parses a Microsoft mixed-endian GUID string into 16 RFC 4122 bytes.
    pub fn from_guid_ms(input: String) -> Result<Vec<u8>, String> {
        guid_ms_to_bytes(&input)
            .map(|a| a.to_vec())
            .map_err(|e| e.to_string())
    }

    /// Inspects version and variant of 16 UUID bytes.
    pub fn inspect_uuid(bytes: Vec<u8>) -> Result<JsUuidInfo, String> {
        inspect_uuid(&bytes)
            .map(Into::into)
            .map_err(|e| e.to_string())
    }

    /// Parses a MAC-48 address string into 6 bytes.
    pub fn from_mac(input: String) -> Result<Vec<u8>, String> {
        parse_mac(&input)
            .map(|a| a.to_vec())
            .map_err(|e| e.to_string())
    }

    /// Formats 6 bytes as a MAC-48 address.
    pub fn to_mac(bytes: Vec<u8>, format: Option<JsMacFormat>) -> Result<String, String> {
        format_mac(&bytes, format.map(Into::into).unwrap_or_default()).map_err(|e| e.to_string())
    }

    /// Converts 6-byte MAC-48 to 8-byte EUI-64 (`modified_ipv6` flips the U/L bit).
    pub fn mac_to_eui64(mac: Vec<u8>, modified_ipv6: Option<bool>) -> Result<Vec<u8>, String> {
        mac_to_eui64(&mac, modified_ipv6.unwrap_or(true))
            .map(|a| a.to_vec())
            .map_err(|e| e.to_string())
    }

    /// Extracts 6-byte MAC-48 from 8-byte EUI-64.
    pub fn eui64_to_mac(eui64: Vec<u8>, modified_ipv6: Option<bool>) -> Result<Vec<u8>, String> {
        eui64_to_mac(&eui64, modified_ipv6.unwrap_or(true))
            .map(|a| a.to_vec())
            .map_err(|e| e.to_string())
    }

    /// Parses an IPv4 string into 4 bytes.
    pub fn from_ipv4(ip: String) -> Result<Vec<u8>, String> {
        ipv4_to_bytes(&ip)
            .map(|a| a.to_vec())
            .map_err(|e| e.to_string())
    }

    /// Formats 4 bytes as an IPv4 string.
    pub fn to_ipv4(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_ipv4(&bytes).map_err(|e| e.to_string())
    }

    /// Parses an IPv6 string into 16 bytes.
    pub fn from_ipv6(ip: String) -> Result<Vec<u8>, String> {
        ipv6_to_bytes(&ip)
            .map(|a| a.to_vec())
            .map_err(|e| e.to_string())
    }

    /// Formats 16 bytes as a canonical compressed IPv6 string.
    pub fn to_ipv6(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_ipv6(&bytes).map_err(|e| e.to_string())
    }

    /// Formats 16 bytes as a full uncompressed IPv6 string.
    pub fn to_ipv6_expanded(bytes: Vec<u8>) -> Result<String, String> {
        bytes_to_ipv6_expanded(&bytes).map_err(|e| e.to_string())
    }

    /// Decodes 4-byte or 8-byte Unix timestamp bytes into an ISO-8601 UTC string.
    pub fn bytes_to_iso8601(
        bytes: Vec<u8>,
        endian: Option<JsEndian>,
        unit: Option<JsTimestampUnit>,
    ) -> Result<String, String> {
        bytes_to_iso8601(
            &bytes,
            endian.map(Into::into).unwrap_or_default(),
            unit.map(Into::into).unwrap_or_default(),
        )
        .map_err(|e| e.to_string())
    }

    /// Encodes an ISO-8601 UTC string into 8-byte timestamp bytes.
    pub fn iso8601_to_bytes(
        input: String,
        endian: Option<JsEndian>,
        unit: Option<JsTimestampUnit>,
    ) -> Result<Vec<u8>, String> {
        iso8601_to_bytes(
            &input,
            endian.map(Into::into).unwrap_or_default(),
            unit.map(Into::into).unwrap_or_default(),
        )
        .map(|a| a.to_vec())
        .map_err(|e| e.to_string())
    }

    /// Converts a Unix timestamp decimal string to ISO-8601 UTC.
    pub fn unix_to_iso8601(decimal: String, unit: Option<JsTimestampUnit>) -> Result<String, String> {
        let v: i64 = decimal.trim().parse().map_err(|e| format!("invalid timestamp: {e}"))?;
        unix_to_iso8601(v, unit.map(Into::into).unwrap_or_default()).map_err(|e| e.to_string())
    }

    /// Parses an ISO-8601 UTC string into a Unix timestamp decimal string.
    pub fn iso8601_to_unix(input: String, unit: Option<JsTimestampUnit>) -> Result<String, String> {
        iso8601_to_unix(&input, unit.map(Into::into).unwrap_or_default())
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    }
}