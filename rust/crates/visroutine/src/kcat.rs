// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D4 (Khoros 2 Design toolbox, file-sequencing utility).
// Spec: docs/cleanroom/kcat.md

use std::cmp::Ordering;
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq)]
enum Part {
    Num(u128),
    Text(String),
}

impl PartialOrd for Part {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Part {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Part::Num(a), Part::Num(b)) => a.cmp(b),
            (Part::Text(a), Part::Text(b)) => a.cmp(b),
            (Part::Num(_), Part::Text(_)) => Ordering::Less,
            (Part::Text(_), Part::Num(_)) => Ordering::Greater,
        }
    }
}

fn natural_key(path: &str) -> Vec<Part> {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut digits = false;
    for ch in base.chars() {
        if ch.is_ascii_digit() {
            if !digits && !cur.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut cur)));
            }
            digits = true;
            cur.push(ch);
        } else {
            if digits && !cur.is_empty() {
                let n = cur.parse::<u128>().unwrap_or(0);
                parts.push(Part::Num(n));
                cur.clear();
            }
            digits = false;
            cur.push(ch);
        }
    }
    if digits {
        let n = cur.parse::<u128>().unwrap_or(0);
        parts.push(Part::Num(n));
    } else {
        parts.push(Part::Text(cur));
    }
    parts
}

pub fn sequence(patterns: &[String], reverse: bool) -> Vec<String> {
    let mut files = Vec::new();
    for pat in patterns {
        let hits: Vec<String> = match glob::glob(pat) {
            Ok(paths) => paths
                .filter_map(|p| p.ok())
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
            Err(_) => Vec::new(),
        };
        if hits.is_empty() {
            if Path::new(pat).exists() {
                files.push(pat.clone());
            }
        } else {
            let mut hits = hits;
            hits.sort_by_key(|a| natural_key(a));
            files.extend(hits);
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for f in files {
        if seen.insert(f.clone()) {
            out.push(f);
        }
    }
    if reverse {
        out.reverse();
    }
    out
}

pub fn steps(files: &[String], loops: i32, bounce: bool) -> Vec<String> {
    let order: Vec<String> = if bounce && files.len() > 2 {
        let mut v = files.to_vec();
        if files.len() > 2 {
            let back: Vec<String> = files
                .iter()
                .rev()
                .skip(1)
                .take(files.len() - 2)
                .cloned()
                .collect();
            v.extend(back);
        }
        v
    } else {
        files.to_vec()
    };
    if loops <= 0 {
        return order;
    }
    let mut out = Vec::new();
    for _ in 0..loops {
        out.extend(order.iter().cloned());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_and_bounce() {
        let dir = std::env::temp_dir().join(format!("vr-kcat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for n in [10, 2, 1] {
            std::fs::write(dir.join(format!("frame{n}.viff")), n.to_string()).unwrap();
        }
        let pat = dir.join("frame*.viff").to_string_lossy().into_owned();
        let seq = sequence(&[pat], false);
        let names: Vec<String> = seq
            .iter()
            .map(|p| p.rsplit('/').next().unwrap().to_string())
            .collect();
        assert_eq!(names, vec!["frame1.viff", "frame2.viff", "frame10.viff"]);
        assert_eq!(
            steps(&["a".into(), "b".into(), "c".into()], 2, true),
            ["a", "b", "c", "b", "a", "b", "c", "b"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
