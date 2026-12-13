// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D5 (Khoros 2 Envision toolbox, automatic colour map). Method names
// are INFERRED (see docs/cleanroom/kautocolor.md).

use ndarray::{Array1, Array2, Axis};

use crate::array::{linspace, numpy_rint, Array, DType};
use crate::error::{Error, Result};

pub const METHODS: &[&str] = &["grey", "rainbow", "distinct"];
const GOLDEN: f64 = 0.618033988749895;

#[derive(Clone, Debug)]
pub struct AutoColor {
    pub index: Vec<i32>,
    pub index_shape: Vec<usize>,
    pub cmap: Vec<[u8; 3]>,
}

pub fn make_map(n: usize, method: &str) -> Result<Vec<[u8; 3]>> {
    if n < 1 {
        return Err(Error::new("need at least one colour"));
    }
    if !METHODS.contains(&method) {
        return Err(Error::new(
            "method must be one of ('grey', 'rainbow', 'distinct')",
        ));
    }
    if method == "grey" {
        let v = Array1::from_vec(linspace(0.0, 255.0, n));
        let rounded: Vec<u8> = v
            .iter()
            .map(|x| numpy_rint(*x).clamp(0.0, 255.0) as u8)
            .collect();
        let col = Array1::from_vec(rounded);
        let views = [col.view(), col.view(), col.view()];
        let stacked = ndarray::stack(Axis(1), &views).map_err(|e| Error::new(e.to_string()))?;
        return Ok(rows3(&stacked));
    }
    let hues: Vec<f64> = if method == "rainbow" {
        linspace(0.0, 0.75, n)
    } else {
        (0..n).map(|i| (i as f64 * GOLDEN) % 1.0).collect()
    };
    let hue_arr = Array1::from_vec(hues);
    let mut flat = Vec::with_capacity(n * 3);
    for h in hue_arr.iter() {
        let (r, g, b) = hsv_to_rgb(*h, 1.0, 1.0);
        flat.push(numpy_rint(r * 255.0).clamp(0.0, 255.0) as u8);
        flat.push(numpy_rint(g * 255.0).clamp(0.0, 255.0) as u8);
        flat.push(numpy_rint(b * 255.0).clamp(0.0, 255.0) as u8);
    }
    let cmap = Array2::from_shape_vec((n, 3), flat).map_err(|e| Error::new(e.to_string()))?;
    Ok(rows3(&cmap))
}

fn rows3(a: &Array2<u8>) -> Vec<[u8; 3]> {
    a.rows().into_iter().map(|r| [r[0], r[1], r[2]]).collect()
}

pub fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (f64, f64, f64) {
    if s == 0.0 {
        return (v, v, v);
    }
    let i = (h * 6.0) as i32;
    let f = (h * 6.0) - i as f64;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

pub fn autocolor(data: &Array, method: &str, levels: usize) -> Result<AutoColor> {
    if data.values.is_empty() {
        return Err(Error::new("data is empty"));
    }
    if !METHODS.contains(&method) {
        return Err(Error::new(
            "method must be one of ('grey', 'rainbow', 'distinct')",
        ));
    }
    if data.dtype.is_integer() {
        if let Some(ints) = &data.ints {
            let mut uniq = ints.clone();
            uniq.sort();
            uniq.dedup();
            if uniq.len() <= levels {
                let index = ints
                    .iter()
                    .map(|v| uniq.binary_search(v).unwrap_or(0) as i32)
                    .collect();
                return Ok(AutoColor {
                    index,
                    index_shape: data.shape.clone(),
                    cmap: make_map(uniq.len(), method)?,
                });
            }
        }
    }
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for v in &data.values {
        if !v.is_nan() {
            lo = lo.min(*v);
            hi = hi.max(*v);
        }
    }
    if !lo.is_finite() {
        lo = 0.0;
        hi = 0.0;
    }
    let span = if hi > lo { hi - lo } else { 1.0 };
    let last = (levels.saturating_sub(1)) as f64;
    let index = data
        .values
        .iter()
        .map(|v| {
            let x = if v.is_nan() { lo } else { *v };
            let y = numpy_rint((x - lo) / span * last);
            y.clamp(0.0, last) as i32
        })
        .collect();
    Ok(AutoColor {
        index,
        index_shape: data.shape.clone(),
        cmap: make_map(levels.max(1), method)?,
    })
}

pub fn apply(index: &[i32], cmap: &[[u8; 3]]) -> Array {
    let mut values = Vec::with_capacity(index.len() * 3);
    let mut ints = Vec::with_capacity(index.len() * 3);
    for i in index {
        let c = cmap.get(*i as usize).copied().unwrap_or([0, 0, 0]);
        for ch in c {
            values.push(ch as f64);
            ints.push(ch as i64);
        }
    }
    Array {
        shape: Vec::new(),
        dtype: DType::U8,
        values,
        ints: Some(ints),
    }
}

pub fn apply_shaped(color: &AutoColor) -> Array {
    let mut arr = apply(&color.index, &color.cmap);
    let mut shape = color.index_shape.clone();
    shape.push(3);
    arr.shape = shape;
    arr
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::array::{u8_array, Array};

    #[test]
    fn integer_labels_and_grey() {
        let data = Array {
            shape: vec![2, 2],
            dtype: DType::I64,
            values: vec![5.0, 7.0, 7.0, 9.0],
            ints: Some(vec![5, 7, 7, 9]),
        };
        let c = autocolor(&data, "distinct", 256).unwrap();
        assert_eq!(c.index, vec![0, 1, 1, 2]);
        assert_eq!(c.cmap.len(), 3);
        assert_eq!(c.cmap, vec![[255, 0, 0], [0, 74, 255], [149, 255, 0]]);
        let floats = Array::f64(vec![5], linspace(0.0, 1.0, 5)).unwrap();
        let g = autocolor(&floats, "grey", 5).unwrap();
        assert_eq!(g.index, vec![0, 1, 2, 3, 4]);
        assert_eq!(g.cmap[0], [0, 0, 0]);
        assert_eq!(*g.cmap.last().unwrap(), [255, 255, 255]);
        let rgb = apply_shaped(&g);
        assert_eq!(rgb.shape, vec![5, 3]);
        let _ = u8_array(vec![1], &[1]);
    }

    #[test]
    fn rainbow_map() {
        assert_eq!(
            make_map(5, "rainbow").unwrap(),
            vec![
                [255, 0, 0],
                [223, 255, 0],
                [0, 255, 64],
                [0, 159, 255],
                [128, 0, 255],
            ]
        );
    }
}
