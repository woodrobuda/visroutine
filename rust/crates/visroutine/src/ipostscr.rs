// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D6 (Khoros 2 Image toolbox table, hardcopy output),
//          D9 (EPS listed as an output-only format),
//          D12 (Adobe PostScript Language Reference, 3rd ed.: image,
//          colorimage, DSC 3.0 and EPSF 3.0).
// Spec: docs/cleanroom/ipostscr.md

use crate::array::{numpy_rint, Array};
use crate::error::{Error, Result};

pub const POINTS_PER_INCH: f64 = 72.0;

#[derive(Clone, Debug)]
pub struct Raster {
    pub height: usize,
    pub width: usize,
    pub channels: usize,
    pub samples: Vec<f64>,
    pub u8_samples: Option<Vec<u8>>,
}

impl Raster {
    pub fn from_array(arr: &Array) -> Result<Self> {
        let (height, width, channels) = match arr.shape.as_slice() {
            [h, w] => (*h, *w, 1usize),
            [h, w, 1] => (*h, *w, 1usize),
            [h, w, c] => (*h, *w, *c),
            _ => return Err(Error::new("image must be (h, w) gray or (h, w, 3) colour")),
        };
        if height == 0 || width == 0 || arr.values.is_empty() {
            return Err(Error::new("image is empty"));
        }
        let u8_samples = if arr.dtype == crate::array::DType::U8 {
            Some(arr.values.iter().map(|v| *v as u8).collect())
        } else {
            None
        };
        Ok(Self {
            height,
            width,
            channels,
            samples: arr.values.clone(),
            u8_samples,
        })
    }

    pub fn gray_u8(height: usize, width: usize, data: Vec<u8>) -> Self {
        Self {
            height,
            width,
            channels: 1,
            samples: data.iter().map(|b| *b as f64).collect(),
            u8_samples: Some(data),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PsOptions {
    pub width_in: Option<f64>,
    pub height_in: Option<f64>,
    pub x_off_in: f64,
    pub y_off_in: f64,
    pub eps: bool,
    pub invert: bool,
    pub title: String,
}

impl Default for PsOptions {
    fn default() -> Self {
        Self {
            width_in: None,
            height_in: None,
            x_off_in: 0.0,
            y_off_in: 0.0,
            eps: true,
            invert: false,
            title: "ipostscr output".into(),
        }
    }
}

pub fn to_bytes(image: &Raster, invert: bool) -> Result<Vec<u8>> {
    if !(image.channels == 1 || image.channels == 3) {
        return Err(Error::new("image must be (h, w) gray or (h, w, 3) colour"));
    }
    let n = image.height * image.width * image.channels;
    if n == 0 || image.samples.len() < n {
        return Err(Error::new("image is empty"));
    }
    let mut out = if let Some(raw) = &image.u8_samples {
        raw.clone()
    } else {
        let work = &image.samples[..n];
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for v in work {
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
        work.iter()
            .map(|v| {
                let x = if v.is_nan() { lo } else { *v };
                let y = numpy_rint((x - lo) / span * 255.0);
                y.clamp(0.0, 255.0) as u8
            })
            .collect()
    };
    if invert {
        for b in &mut out {
            *b = 255u8.wrapping_sub(*b);
        }
    }
    Ok(out)
}

pub fn write_postscript(image: &Raster, opt: &PsOptions) -> Result<((i32, i32, i32, i32), String)> {
    let data = to_bytes(image, opt.invert)?;
    let rows = image.height;
    let cols = image.width;
    let colour = image.channels == 3;
    let (mut width_in, mut height_in) = (opt.width_in, opt.height_in);
    if width_in.is_none() && height_in.is_none() {
        width_in = Some(cols as f64 / POINTS_PER_INCH);
        height_in = Some(rows as f64 / POINTS_PER_INCH);
    } else if width_in.is_none() {
        width_in = Some(height_in.unwrap() * cols as f64 / rows as f64);
    } else if height_in.is_none() {
        height_in = Some(width_in.unwrap() * rows as f64 / cols as f64);
    }
    let width_in = width_in.unwrap();
    let height_in = height_in.unwrap();
    if width_in <= 0.0 || height_in <= 0.0 {
        return Err(Error::new("width and height must be positive"));
    }
    let wpt = width_in * POINTS_PER_INCH;
    let hpt = height_in * POINTS_PER_INCH;
    let xpt = opt.x_off_in * POINTS_PER_INCH;
    let ypt = opt.y_off_in * POINTS_PER_INCH;
    let bbox = (
        xpt.floor() as i32,
        ypt.floor() as i32,
        (xpt + wpt).ceil() as i32,
        (ypt + hpt).ceil() as i32,
    );
    let header = if opt.eps {
        "%!PS-Adobe-3.0 EPSF-3.0"
    } else {
        "%!PS-Adobe-3.0"
    };
    let title = opt.title.replace('\n', " ");
    let mut text = String::new();
    text.push_str(header);
    text.push('\n');
    text.push_str("%%Creator: visroutine ipostscr\n");
    text.push_str(&format!("%%Title: {title}\n"));
    text.push_str(&format!(
        "%%BoundingBox: {} {} {} {}\n",
        bbox.0, bbox.1, bbox.2, bbox.3
    ));
    text.push_str("%%Pages: 1\n%%EndComments\n%%Page: 1 1\n");
    text.push_str("gsave\n");
    text.push_str(&format!(
        "{xpt:.3} {ypt:.3} translate\n{wpt:.3} {hpt:.3} scale\n"
    ));
    let rowbytes = cols * if colour { 3 } else { 1 };
    text.push_str(&format!("/rowstr {rowbytes} string def\n"));
    let matrix = format!("[{cols} 0 0 -{rows} 0 {rows}]");
    if colour {
        text.push_str(&format!(
            "{cols} {rows} 8 {matrix}\n{{currentfile rowstr readhexstring pop}}\nfalse 3 colorimage\n"
        ));
    } else {
        text.push_str(&format!(
            "{cols} {rows} 8 {matrix}\n{{currentfile rowstr readhexstring pop}}\nimage\n"
        ));
    }
    for r in 0..rows {
        let row = &data[r * rowbytes..(r + 1) * rowbytes];
        let hexrow = hex_encode(row);
        let bytes = hexrow.as_bytes();
        let mut k = 0;
        while k < bytes.len() {
            let end = (k + 72).min(bytes.len());
            text.push_str(std::str::from_utf8(&bytes[k..end]).unwrap());
            text.push('\n');
            k = end;
        }
    }
    text.push_str("grestore\n");
    if !opt.eps {
        text.push_str("showpage\n");
    }
    text.push_str("%%Trailer\n%%EOF\n");
    Ok((bbox, text))
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0xf) as usize] as char);
    }
    s
}

pub fn load_path(path: &std::path::Path) -> Result<Raster> {
    let name = path.to_string_lossy();
    if name.ends_with(".npy") {
        let arr = crate::array::load_npy(&std::fs::read(path)?)?;
        return Raster::from_array(&arr);
    }
    load_raster(path)
}

#[cfg(feature = "images")]
pub fn load_raster(path: &std::path::Path) -> Result<Raster> {
    let img = image::ImageReader::open(path)
        .map_err(|e| Error::new(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| Error::new(e.to_string()))?
        .decode()
        .map_err(|e| Error::new(e.to_string()))?;
    let (h, w, c, data) = match img {
        image::DynamicImage::ImageLuma8(g) => {
            (g.height() as usize, g.width() as usize, 1, g.into_raw())
        }
        image::DynamicImage::ImageRgb8(g) => {
            (g.height() as usize, g.width() as usize, 3, g.into_raw())
        }
        image::DynamicImage::ImageRgba8(g) => {
            (g.height() as usize, g.width() as usize, 4, g.into_raw())
        }
        image::DynamicImage::ImageLumaA8(g) => {
            (g.height() as usize, g.width() as usize, 2, g.into_raw())
        }
        _ => return Err(Error::new("unsupported raster mode")),
    };
    Ok(Raster {
        height: h,
        width: w,
        channels: c,
        samples: data.iter().map(|b| *b as f64).collect(),
        u8_samples: Some(data),
    })
}

#[cfg(not(feature = "images"))]
pub fn load_raster(_path: &std::path::Path) -> Result<Raster> {
    Err(Error::new(
        "non-.npy input needs the image codecs (cargo feature `images`)",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gray_eps_matches_the_python_fixture() {
        let img = Raster::gray_u8(3, 4, (0..12).collect());
        let opt = PsOptions {
            width_in: Some(2.0),
            ..PsOptions::default()
        };
        let (bbox, text) = write_postscript(&img, &opt).unwrap();
        assert_eq!(bbox, (0, 0, 144, 108));
        assert!(text.starts_with("%!PS-Adobe-3.0 EPSF-3.0\n"));
        assert!(text.contains("%%BoundingBox: 0 0 144 108"));
        assert!(text.contains("\nimage\n"));
        assert!(!text.contains("showpage"));
        assert!(text.replace('\n', "").contains("000102030405060708090a0b"));
        assert!(text.trim_end().ends_with("%%EOF"));
    }

    #[test]
    fn colour_page_and_scaling() {
        let mut samples = vec![0.0; 12];
        samples[0] = 1.0;
        samples[1] = 0.5;
        samples[2] = 0.0;
        let img = Raster {
            height: 2,
            width: 2,
            channels: 3,
            samples,
            u8_samples: None,
        };
        let opt = PsOptions {
            eps: false,
            invert: true,
            ..PsOptions::default()
        };
        let (_, t) = write_postscript(&img, &opt).unwrap();
        assert!(t.starts_with("%!PS-Adobe-3.0\n"));
        assert!(t.contains("colorimage"));
        assert!(t.contains("showpage"));
        assert!(t.contains("007fffffffff"));
        let err = to_bytes(
            &Raster {
                height: 2,
                width: 2,
                channels: 2,
                samples: vec![0.0; 8],
                u8_samples: Some(vec![0; 8]),
            },
            false,
        );
        assert!(err.is_err());
    }
}
