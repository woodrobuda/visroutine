// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D2, D7 s7.2, D8 s8.2. The on-disk container is standard GNU gdbm
// only. KRI's modified header is not documented and is not parsed.
// Spec: docs/cleanroom/kgdbm_dump.md

use std::path::Path;

#[cfg(not(feature = "gdbm"))]
use crate::error::Error;
use crate::error::Result;

#[derive(Clone, Debug)]
pub struct Entry {
    pub key: Vec<u8>,
    pub segment: String,
    pub attribute: String,
    pub kind: &'static str,
    pub value: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct AttributeRecord {
    pub data_type: i32,
    pub num_args: i32,
    pub values_per_arg: i32,
    pub raw: Vec<u8>,
}

pub fn parse_key(key: &[u8]) -> (String, String, &'static str) {
    let text = latin1(key);
    let text = text.trim_end_matches('\u{0000}');
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() >= 3 && parts.last() == Some(&"") {
        let seg = parts[0];
        let attr = parts[1..parts.len() - 1].join(":");
        if !seg.is_empty() && attr.is_empty() {
            return (seg.to_string(), String::new(), "segment-data");
        }
        if seg.is_empty() && !attr.is_empty() {
            return (String::new(), attr, "global-attribute");
        }
        if !seg.is_empty() && !attr.is_empty() {
            return (seg.to_string(), attr, "attribute");
        }
    }
    (String::new(), String::new(), "other")
}

pub fn decode_attribute(value: &[u8], little: bool) -> Option<AttributeRecord> {
    if value.len() < 12 {
        return None;
    }
    let (dtype, nargs, nvals) = if little {
        (
            i32::from_le_bytes(value[0..4].try_into().ok()?),
            i32::from_le_bytes(value[4..8].try_into().ok()?),
            i32::from_le_bytes(value[8..12].try_into().ok()?),
        )
    } else {
        (
            i32::from_be_bytes(value[0..4].try_into().ok()?),
            i32::from_be_bytes(value[4..8].try_into().ok()?),
            i32::from_be_bytes(value[8..12].try_into().ok()?),
        )
    };
    if nargs < 0 || nvals < 0 {
        return None;
    }
    Some(AttributeRecord {
        data_type: dtype,
        num_args: nargs,
        values_per_arg: nvals,
        raw: value[12..].to_vec(),
    })
}

pub fn entries(db: &[(Vec<u8>, Vec<u8>)]) -> Vec<Entry> {
    let mut keys: Vec<&(Vec<u8>, Vec<u8>)> = db.iter().collect();
    keys.sort_by(|a, b| a.0.cmp(&b.0));
    keys.into_iter()
        .map(|(key, value)| {
            let (segment, attribute, kind) = parse_key(key);
            Entry {
                key: key.clone(),
                segment,
                attribute,
                kind,
                value: value.clone(),
            }
        })
        .collect()
}

pub fn format_dump(items: &[Entry], little: bool, max_bytes: usize) -> String {
    let mut lines = Vec::new();
    for e in items {
        let label = latin1(&e.key).trim_end_matches('\u{0000}').to_string();
        if e.kind == "attribute" || e.kind == "global-attribute" {
            if let Some(rec) = decode_attribute(&e.value, little) {
                let shown = &rec.raw[..rec.raw.len().min(max_bytes)];
                lines.push(format!(
                    "{label}\tattribute type={} args={} per_arg={} bytes={} data={}",
                    rec.data_type,
                    rec.num_args,
                    rec.values_per_arg,
                    rec.raw.len(),
                    hex(shown)
                ));
                continue;
            }
        }
        let shown = &e.value[..e.value.len().min(max_bytes)];
        lines.push(format!(
            "{label}\t{} bytes={} data={}",
            e.kind,
            e.value.len(),
            hex(shown)
        ));
    }
    if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|b| *b as char).collect()
}

fn hex(bytes: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 0xf) as usize] as char);
    }
    s
}

pub fn open_standard(path: &Path) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
    #[cfg(feature = "gdbm")]
    {
        crate::gdbm_ffi::read_all(path)
    }
    #[cfg(not(feature = "gdbm"))]
    {
        let _ = path;
        Err(Error::new(
            "kgdbm_dump needs the optional gdbm cargo feature (GNU gdbm, GPL-3.0). It is off in this build. KRI-modified headers are not documented and are not parsed.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_and_attribute_decoding() {
        assert_eq!(parse_key(b"value::").2, "segment-data");
        assert_eq!(parse_key(b"value:size:").2, "attribute");
        assert_eq!(parse_key(b":date:").2, "global-attribute");
        assert_eq!(parse_key(b"junk").2, "other");
        let mut rec = Vec::new();
        rec.extend_from_slice(&4i32.to_be_bytes());
        rec.extend_from_slice(&1i32.to_be_bytes());
        rec.extend_from_slice(&2i32.to_be_bytes());
        rec.extend_from_slice(&[0, 0, 0, 8, 0, 0, 0, 9]);
        let mut date = Vec::new();
        date.extend_from_slice(&1i32.to_be_bytes());
        date.extend_from_slice(&1i32.to_be_bytes());
        date.extend_from_slice(&3i32.to_be_bytes());
        date.extend_from_slice(b"abc");
        let db = vec![
            (b"value:size:".to_vec(), rec),
            (b"value::".to_vec(), vec![1, 2]),
            (b":date:".to_vec(), date),
        ];
        let out = format_dump(&entries(&db), false, 32);
        assert!(out.contains("value:size:\tattribute type=4 args=1 per_arg=2 bytes=8"));
        assert!(out.contains("value::\tsegment-data bytes=2 data=0102"));
        assert!(out.lines().next().unwrap().starts_with(":date:"));
        let little = decode_attribute(&[4u8, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0], true).unwrap();
        assert_eq!(
            (little.data_type, little.num_args, little.values_per_arg),
            (4, 1, 2)
        );
        assert!(decode_attribute(b"short", false).is_none());
    }
}
