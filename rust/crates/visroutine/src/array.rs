// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: numpy .npy format (public) and numpy.savetxt/loadtxt defaults used by kmsquish.

use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DType {
    F64,
    F32,
    I64,
    I32,
    I16,
    I8,
    U64,
    U32,
    U16,
    U8,
    Bool,
}

impl DType {
    pub fn is_integer(self) -> bool {
        matches!(
            self,
            DType::I64
                | DType::I32
                | DType::I16
                | DType::I8
                | DType::U64
                | DType::U32
                | DType::U16
                | DType::U8
        )
    }

    pub fn itemsize(self) -> usize {
        match self {
            DType::F64 | DType::I64 | DType::U64 => 8,
            DType::F32 | DType::I32 | DType::U32 => 4,
            DType::I16 | DType::U16 => 2,
            DType::I8 | DType::U8 | DType::Bool => 1,
        }
    }

    pub fn descr(self) -> &'static str {
        match self {
            DType::F64 => "<f8",
            DType::F32 => "<f4",
            DType::I64 => "<i8",
            DType::I32 => "<i4",
            DType::I16 => "<i2",
            DType::I8 => "|i1",
            DType::U64 => "<u8",
            DType::U32 => "<u4",
            DType::U16 => "<u2",
            DType::U8 => "|u1",
            DType::Bool => "|b1",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Array {
    pub shape: Vec<usize>,
    pub dtype: DType,
    pub values: Vec<f64>,
    pub ints: Option<Vec<i64>>,
}

impl Array {
    pub fn f64(shape: Vec<usize>, values: Vec<f64>) -> Result<Self> {
        let n: usize = shape.iter().product();
        if n != values.len() {
            return Err(Error::new("shape does not match the number of values"));
        }
        Ok(Self {
            shape,
            dtype: DType::F64,
            values,
            ints: None,
        })
    }

    pub fn from_rows(rows: &[Vec<f64>]) -> Result<Self> {
        if rows.is_empty() {
            return Err(Error::new("map is empty"));
        }
        let cols = rows[0].len();
        let mut values = Vec::with_capacity(rows.len() * cols);
        for row in rows {
            if row.len() != cols {
                return Err(Error::new("ragged rows"));
            }
            values.extend_from_slice(row);
        }
        Self::f64(vec![rows.len(), cols], values)
    }

    pub fn ndim(&self) -> usize {
        self.shape.len()
    }

    pub fn as_matrix(&self) -> Result<(usize, usize, Vec<f64>)> {
        let (rows, cols, values) = match self.shape.as_slice() {
            [n] => (*n, 1, self.values.clone()),
            [r, c] => {
                if *c == 0 {
                    return Err(Error::new("map has no columns"));
                }
                (*r, *c, self.values.clone())
            }
            _ => return Err(Error::new("map must be 1-D or 2-D (entries x columns)")),
        };
        if cols == 0 {
            return Err(Error::new("map has no columns"));
        }
        Ok((rows, cols, values))
    }
}

pub fn numpy_rint(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let neg = x.is_sign_negative();
    let y = x.abs();
    let f = y.floor();
    let d = y - f;
    let round_up = d > 0.5 || ((d - 0.5).abs() < f64::EPSILON && (f as i64) % 2 != 0);
    let r = if round_up { f + 1.0 } else { f };
    if neg && r != 0.0 {
        -r
    } else {
        r
    }
}

pub fn linspace(start: f64, stop: f64, n: usize) -> Vec<f64> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![start];
    }
    let step = (stop - start) / (n - 1) as f64;
    let mut v: Vec<f64> = (0..n).map(|i| start + step * i as f64).collect();
    if let Some(last) = v.last_mut() {
        *last = stop;
    }
    v
}

/// NumPy `%.18e` (at least two exponent digits and an explicit sign).
pub fn numpy_e(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x.is_sign_negative() {
            "-inf".into()
        } else {
            "inf".into()
        };
    }
    let s = format!("{x:.18e}");
    let (mant, exp) = s.split_once('e').unwrap_or((s.as_str(), "0"));
    let e: i32 = exp.parse().unwrap_or(0);
    format!("{mant}e{e:+03}")
}

pub fn savetxt(arr: &Array) -> String {
    let (rows, cols) = match arr.shape.as_slice() {
        [n] => (1, *n),
        [r, c] => (*r, *c),
        _ => (arr.values.len(), 1),
    };
    let mut out = String::new();
    if rows == 0 || cols == 0 {
        return out;
    }
    for r in 0..rows {
        for c in 0..cols {
            if c > 0 {
                out.push(',');
            }
            out.push_str(&numpy_e(arr.values[r * cols + c]));
        }
        out.push('\n');
    }
    out
}

pub fn loadtxt(text: &str) -> Result<Array> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = Vec::new();
        for part in line.split(',') {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            let v: f64 = p
                .parse()
                .map_err(|_| Error::new(format!("could not parse '{p}'")))?;
            cols.push(v);
        }
        if !cols.is_empty() {
            rows.push(cols);
        }
    }
    if rows.is_empty() {
        return Err(Error::new("map is empty"));
    }
    Array::from_rows(&rows)
}

pub fn load_map_file(path: &std::path::Path) -> Result<Array> {
    let name = path.to_string_lossy();
    if name.ends_with(".npy") {
        load_npy(&std::fs::read(path)?)
    } else {
        let text = std::fs::read_to_string(path)?;
        loadtxt(&text)
    }
}

pub fn save_map_file(path: &std::path::Path, arr: &Array) -> Result<()> {
    let name = path.to_string_lossy();
    if name.ends_with(".npy") {
        std::fs::write(path, save_npy(arr)?)?;
    } else {
        std::fs::write(path, savetxt(arr))?;
    }
    Ok(())
}

pub fn save_npy(arr: &Array) -> Result<Vec<u8>> {
    let descr = arr.dtype.descr();
    let mut out = npy_header(descr, &arr.shape);
    match arr.dtype {
        DType::F64 => {
            for v in &arr.values {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        DType::U8 => {
            for v in &arr.values {
                out.push(numpy_rint(*v).clamp(0.0, 255.0) as u8);
            }
        }
        DType::I64 => {
            let ints = arr.ints.clone().ok_or_else(|| Error::new("missing ints"))?;
            for v in ints {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        DType::I32 => {
            let ints = arr.ints.clone().ok_or_else(|| Error::new("missing ints"))?;
            for v in ints {
                out.extend_from_slice(&(v as i32).to_le_bytes());
            }
        }
        other => {
            return Err(Error::new(format!("cannot write dtype {other:?}")));
        }
    }
    Ok(out)
}

pub fn load_npy(bytes: &[u8]) -> Result<Array> {
    if bytes.len() < 10 || &bytes[0..6] != b"\x93NUMPY" {
        return Err(Error::new("not a .npy file"));
    }
    let major = bytes[6];
    let (hlen, rest) = if major == 1 {
        let h = u16::from_le_bytes([bytes[8], bytes[9]]) as usize;
        (h, &bytes[10..])
    } else if major == 2 || major == 3 {
        if bytes.len() < 12 {
            return Err(Error::new("truncated .npy header"));
        }
        let h = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        (h, &bytes[12..])
    } else {
        return Err(Error::new("unsupported .npy version"));
    };
    if rest.len() < hlen {
        return Err(Error::new("truncated .npy header"));
    }
    let header = String::from_utf8_lossy(&rest[..hlen]).to_string();
    let payload = &rest[hlen..];
    let descr = capture(&header, "'descr':").ok_or_else(|| Error::new("npy descr missing"))?;
    let fortran = header.contains("'fortran_order': True");
    if fortran {
        return Err(Error::new(
            "fortran-order .npy is not written by visroutine",
        ));
    }
    let shape = parse_shape(&header)?;
    let (dtype, endian) = parse_descr(&descr)?;
    let n: usize = if shape.is_empty() {
        1
    } else {
        shape.iter().product()
    };
    let item = dtype.itemsize();
    if payload.len() < n * item {
        return Err(Error::new("truncated .npy payload"));
    }
    let mut values = Vec::with_capacity(n);
    let mut ints = Vec::with_capacity(n);
    for i in 0..n {
        let sl = &payload[i * item..(i + 1) * item];
        let (f, iv) = read_item(dtype, endian, sl)?;
        values.push(f);
        if let Some(iv) = iv {
            ints.push(iv);
        }
    }
    Ok(Array {
        shape,
        dtype,
        values,
        ints: if dtype.is_integer() { Some(ints) } else { None },
    })
}

fn read_item(dtype: DType, endian: Endian, sl: &[u8]) -> Result<(f64, Option<i64>)> {
    let be = endian == Endian::Big;
    let num = |b: &[u8]| -> u64 {
        let mut v = 0u64;
        if be {
            for x in b {
                v = (v << 8) | *x as u64;
            }
        } else {
            for (i, x) in b.iter().enumerate() {
                v |= (*x as u64) << (8 * i);
            }
        }
        v
    };
    Ok(match dtype {
        DType::F64 => (f64::from_bits(num(sl)), None),
        DType::F32 => (f32::from_bits(num(sl) as u32) as f64, None),
        DType::I64 => {
            let v = num(sl) as i64;
            (v as f64, Some(v))
        }
        DType::I32 => {
            let v = num(sl) as u32 as i32 as i64;
            (v as f64, Some(v))
        }
        DType::I16 => {
            let v = num(sl) as u16 as i16 as i64;
            (v as f64, Some(v))
        }
        DType::I8 => {
            let v = sl[0] as i8 as i64;
            (v as f64, Some(v))
        }
        DType::U64 => {
            let v = num(sl) as i64;
            (num(sl) as f64, Some(v))
        }
        DType::U32 => {
            let v = num(sl) as i64;
            (v as f64, Some(v))
        }
        DType::U16 => {
            let v = num(sl) as i64;
            (v as f64, Some(v))
        }
        DType::U8 => {
            let v = sl[0] as i64;
            (v as f64, Some(v))
        }
        DType::Bool => {
            let v = if sl[0] == 0 { 0.0 } else { 1.0 };
            (v, None)
        }
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Endian {
    Little,
    Big,
    Native,
}

fn parse_descr(descr: &str) -> Result<(DType, Endian)> {
    let descr = descr.trim().trim_matches('\'').trim_matches('"');
    if descr.is_empty() {
        return Err(Error::new("empty descr"));
    }
    let (endian, rest) = match descr.as_bytes()[0] {
        b'<' | b'|' => (Endian::Little, &descr[1..]),
        b'>' => (Endian::Big, &descr[1..]),
        _ => (Endian::Native, descr),
    };
    let dtype = match rest {
        "f8" => DType::F64,
        "f4" => DType::F32,
        "i8" => DType::I64,
        "i4" => DType::I32,
        "i2" => DType::I16,
        "i1" => DType::I8,
        "u8" => DType::U64,
        "u4" => DType::U32,
        "u2" => DType::U16,
        "u1" => DType::U8,
        "b1" => DType::Bool,
        other => return Err(Error::new(format!("unsupported npy descr '{other}'"))),
    };
    let endian = if dtype.itemsize() == 1 {
        Endian::Little
    } else {
        endian
    };
    Ok((dtype, endian))
}

fn capture(header: &str, key: &str) -> Option<String> {
    let i = header.find(key)?;
    let rest = header[i + key.len()..].trim_start();
    let rest = rest.trim_start_matches(':').trim_start();
    if let Some(stripped) = rest.strip_prefix('\'') {
        let end = stripped.find('\'')?;
        return Some(stripped[..end].to_string());
    }
    if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"')?;
        return Some(stripped[..end].to_string());
    }
    None
}

fn parse_shape(header: &str) -> Result<Vec<usize>> {
    let key = "'shape':";
    let i = header
        .find(key)
        .ok_or_else(|| Error::new("npy shape missing"))?;
    let rest = &header[i + key.len()..];
    let start = rest
        .find('(')
        .ok_or_else(|| Error::new("npy shape missing '('"))?;
    let end = rest[start..]
        .find(')')
        .ok_or_else(|| Error::new("npy shape missing ')'"))?;
    let inner = &rest[start + 1..start + end];
    if inner.trim().is_empty() {
        return Ok(vec![]);
    }
    let mut shape = Vec::new();
    for part in inner.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        shape.push(
            p.parse::<usize>()
                .map_err(|_| Error::new(format!("bad shape dim '{p}'")))?,
        );
    }
    Ok(shape)
}

fn npy_header(descr: &str, shape: &[usize]) -> Vec<u8> {
    let shape_repr = match shape.len() {
        0 => "()".to_string(),
        1 => format!("({},)", shape[0]),
        _ => {
            let parts: Vec<String> = shape.iter().map(|d| d.to_string()).collect();
            format!("({})", parts.join(", "))
        }
    };
    let mut header =
        format!("{{'descr': '{descr}', 'fortran_order': False, 'shape': {shape_repr}, }}");
    if let Some(axis0) = shape.first() {
        let width = axis0.to_string().len();
        let pad = 21usize.saturating_sub(width);
        header.push_str(&" ".repeat(pad));
    }
    let hlen = header.len() + 1;
    // MAGIC_LEN is the 6-byte prefix plus the 2-byte version, then the
    // 2-byte header length. NumPy aligns 10 + hlen to 64 bytes.
    let padlen = 64 - ((10 + hlen) % 64);
    let total = hlen + padlen;
    let mut out = Vec::new();
    out.extend_from_slice(b"\x93NUMPY");
    out.push(1);
    out.push(0);
    out.extend_from_slice(&(total as u16).to_le_bytes());
    out.extend_from_slice(header.as_bytes());
    out.extend(std::iter::repeat_n(b' ', padlen));
    out.push(b'\n');
    out
}

pub fn u8_array(shape: Vec<usize>, samples: &[u8]) -> Array {
    Array {
        shape,
        dtype: DType::U8,
        values: samples.iter().map(|b| *b as f64).collect(),
        ints: Some(samples.iter().map(|b| *b as i64).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_matches_numpy_examples() {
        assert_eq!(numpy_e(2.0), "2.000000000000000000e+00");
        assert_eq!(numpy_e(-1.0), "-1.000000000000000000e+00");
        assert_eq!(numpy_e(0.0), "0.000000000000000000e+00");
        assert_eq!(numpy_e(5f64.sqrt()), "2.236067977499789805e+00");
    }

    #[test]
    fn npy_roundtrip_f64() {
        let a = Array::f64(vec![1, 3], vec![1.0, 2.0, 3.0]).unwrap();
        let bytes = save_npy(&a).unwrap();
        assert_eq!(&bytes[0..6], b"\x93NUMPY");
        let b = load_npy(&bytes).unwrap();
        assert_eq!(b.shape, vec![1, 3]);
        assert_eq!(b.values, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn half_even() {
        assert_eq!(numpy_rint(127.5) as u8, 128);
        assert_eq!(numpy_rint(63.75) as u8, 64);
        assert_eq!(numpy_rint(191.25) as u8, 191);
    }
}
