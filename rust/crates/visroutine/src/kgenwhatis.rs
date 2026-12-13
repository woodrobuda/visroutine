// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D7/D8 section 5, D14 (whatis line "name (section) - summary").
// Spec: docs/cleanroom/kgenwhatis.md

use std::path::Path;

use std::sync::LazyLock;

use regex::Regex;

static FONT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\.[BI]\s+").unwrap());
static SH_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)^\s*\.SH\s+"?NAME"?\s*$"#).unwrap());
static FONT_ESC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\f[BIRP]").unwrap());
static SECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.(\d[a-z]*)$").unwrap());

pub fn name_line(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    for (i, line) in lines.iter().enumerate() {
        if SH_NAME.is_match(line.trim()) {
            let mut body = Vec::new();
            for nxt in &lines[i + 1..] {
                if nxt.starts_with(".SH") {
                    break;
                }
                if (nxt.starts_with('.') || nxt.starts_with('\''))
                    && !(nxt.starts_with('\\') || nxt.starts_with(".B ") || nxt.starts_with(".I "))
                {
                    continue;
                }
                let cleaned = FONT.replace(nxt, "").trim().to_string();
                body.push(cleaned);
            }
            let joined = body
                .into_iter()
                .filter(|b| !b.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            if joined.is_empty() {
                return None;
            }
            return Some(joined);
        }
    }
    None
}

pub fn whatis_entries(text: &str, section: &str) -> Vec<String> {
    let Some(nl) = name_line(text) else {
        return Vec::new();
    };
    let nl = nl
        .replace("\\-", "-")
        .replace("\\(em", "-")
        .replace("\\\"", "");
    let nl = FONT_ESC.replace_all(&nl, "").into_owned();
    let Some((names, summary)) = nl.split_once(" - ") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for n in names.split(',') {
        let n = n.trim();
        if n.is_empty() {
            continue;
        }
        let left = format!("{n} ({section})");
        let pad = if left.chars().count() < 20 {
            " ".repeat(20 - left.chars().count())
        } else {
            String::new()
        };
        out.push(format!("{left}{pad} - {}", summary.trim()));
    }
    out
}

pub fn scan(dirs: &[impl AsRef<Path>]) -> Vec<String> {
    let sect = &*SECT;
    let mut entries = Vec::new();
    for d in dirs {
        let mut files = Vec::new();
        collect(d.as_ref(), &mut files);
        files.sort();
        for path in files {
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let Some(caps) = sect.captures(name) else {
                continue;
            };
            let section = caps.get(1).unwrap().as_str();
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            entries.extend(whatis_entries(&text, section));
        }
    }
    let mut uniq = Vec::new();
    for e in entries {
        if !uniq.contains(&e) {
            uniq.push(e);
        }
    }
    uniq.sort_by_key(|a| a.to_lowercase());
    uniq
}

fn collect(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut ents: Vec<_> = rd.filter_map(|e| e.ok()).collect();
    ents.sort_by_key(|e| e.file_name());
    for e in ents {
        let path = e.path();
        let ft = match e.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if ft.is_dir() && !ft.is_symlink() {
            collect(&path, out);
        } else if !ft.is_dir() {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kgenman::{generate, ManMeta, ManOpt};

    #[test]
    fn roundtrip_with_kgenman() {
        let meta = ManMeta {
            name: "kthresh".into(),
            binary: None,
            short_description: "threshold a data object".into(),
            description: Some(".dangerous leading dot".into()),
            toolbox: String::new(),
            options: vec![
                ManOpt {
                    flag: "i".into(),
                    arg: Some("infile".into()),
                    required: true,
                    help: "input".into(),
                },
                ManOpt {
                    flag: "t".into(),
                    arg: Some("value".into()),
                    required: false,
                    help: "threshold-value".into(),
                },
            ],
            category: None,
            subcategory: None,
            author: Some("Synthetic Author".into()),
            see_also: vec!["kblur".into()],
        };
        let page = generate(&meta, Some("2026-12-04"));
        assert_eq!(
            whatis_entries(&page, "1"),
            vec!["kthresh (1)          - threshold a data object".to_string()]
        );
    }
}
