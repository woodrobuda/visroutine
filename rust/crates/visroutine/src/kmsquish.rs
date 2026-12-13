// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D3 (Khoros 2 Datamanip toolbox operator table, "Map Operators"),
//          D9 (Khoros 2.0.2 general FAQ, datamanip operator list).
// Spec: docs/cleanroom/kmsquish.md

use ndarray::{Array2, Axis};

use crate::array::Array;
use crate::error::{Error, Result};

pub const METHODS: &[&str] = &["ave", "rms", "max"];

pub fn squish(map: &Array, method: &str, absolute: bool) -> Result<Array> {
    if !METHODS.contains(&method) {
        return Err(Error::new("method must be one of ('ave', 'rms', 'max')"));
    }
    let (rows, cols, values) = map.as_matrix()?;
    let a = Array2::from_shape_vec((rows, cols), values).map_err(|e| Error::new(e.to_string()))?;
    let mut out = Vec::with_capacity(rows);
    for row in a.axis_iter(Axis(0)) {
        let slice = row
            .as_slice()
            .ok_or_else(|| Error::new("non-contiguous row"))?;
        let v = match method {
            "ave" => mean(slice),
            "rms" => rms(slice),
            "max" => maxv(slice, absolute),
            _ => unreachable!(),
        };
        out.push(v);
    }
    Array::f64(vec![rows, 1], out)
}

fn mean(row: &[f64]) -> f64 {
    let mut s = 0.0;
    for x in row {
        if x.is_nan() {
            return f64::NAN;
        }
        s += *x;
    }
    s / row.len() as f64
}

fn rms(row: &[f64]) -> f64 {
    let mut s = 0.0;
    for x in row {
        if x.is_nan() {
            return f64::NAN;
        }
        s += *x * *x;
    }
    (s / row.len() as f64).sqrt()
}

fn maxv(row: &[f64], absolute: bool) -> f64 {
    let mut m = f64::NEG_INFINITY;
    for x in row {
        let v = if absolute { x.abs() } else { *x };
        if v.is_nan() {
            return f64::NAN;
        }
        if v > m {
            m = v;
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::array::Array;

    fn sample() -> Array {
        Array::from_rows(&[vec![1.0, 3.0], vec![-4.0, 2.0], vec![0.0, 0.0]]).unwrap()
    }

    #[test]
    fn methods_match_the_python_fixture() {
        let m = sample();
        let ave = squish(&m, "ave", false).unwrap();
        assert_eq!(ave.values, vec![2.0, -1.0, 0.0]);
        assert_eq!(ave.shape, vec![3, 1]);
        let rms = squish(&m, "rms", false).unwrap();
        assert!((rms.values[0] - 5f64.sqrt()).abs() < 1e-12);
        assert!((rms.values[1] - 10f64.sqrt()).abs() < 1e-12);
        assert_eq!(rms.values[2], 0.0);
        assert_eq!(
            squish(&m, "max", false).unwrap().values,
            vec![3.0, 2.0, 0.0]
        );
        assert_eq!(squish(&m, "max", true).unwrap().values, vec![3.0, 4.0, 0.0]);
    }

    #[test]
    fn rejects_unknown_method() {
        let err = squish(&sample(), "median", false).unwrap_err();
        assert!(err.message.contains("method must be one of"));
    }
}
