// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D10, D11, D7/D8/D9 (toolbox and software-object layout).
// Spec: docs/cleanroom/toolbox-utilities.md

use std::path::{Path, PathBuf};

use regex::Regex;

use crate::diffutil::{read_lines, unified_diff};
use crate::error::{Error, Result};

pub const OBJECT_TYPES: &[&str] = &["kroutine", "xvroutine", "pane", "library", "script"];

#[derive(Clone, Debug)]
pub struct SoftwareObject {
    pub toolbox: String,
    pub otype: String,
    pub name: String,
    pub path: PathBuf,
}

impl SoftwareObject {
    pub fn files(&self) -> Vec<String> {
        let mut out = Vec::new();
        walk_rel(&self.path, &self.path, true, &mut out);
        out
    }
}

pub fn toolbox_name(tb: &Path) -> String {
    let n = normalize(tb);
    n.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string()
}

fn normalize(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    let s = s.trim_end_matches(['/', '\\']);
    PathBuf::from(s)
}

pub fn list_objects(tb: &Path) -> Vec<SoftwareObject> {
    let base = tb.join("objects");
    let mut objs = Vec::new();
    let name = toolbox_name(tb);
    for otype in OBJECT_TYPES {
        let tdir = base.join(otype);
        if !tdir.is_dir() {
            continue;
        }
        let mut names = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&tdir) {
            for ent in rd.flatten() {
                let n = ent.file_name().to_string_lossy().into_owned();
                if n == "CVS" {
                    continue;
                }
                if ent.path().is_dir() {
                    names.push(n);
                }
            }
        }
        names.sort();
        for n in names {
            objs.push(SoftwareObject {
                toolbox: name.clone(),
                otype: (*otype).to_string(),
                name: n.clone(),
                path: tdir.join(n),
            });
        }
    }
    objs
}

pub fn find_objects(
    toolboxes: &[PathBuf],
    pattern: &str,
    otype: Option<&str>,
) -> Vec<SoftwareObject> {
    let mut out = Vec::new();
    for tb in toolboxes {
        for o in list_objects(tb) {
            if fnmatchcase(pattern, &o.name) && otype.map(|t| t == o.otype).unwrap_or(true) {
                out.push(o);
            }
        }
    }
    out
}

pub fn fnmatchcase(pat: &str, name: &str) -> bool {
    let mut re = String::from("(?s)\\A");
    let cs: Vec<char> = pat.chars().collect();
    let mut i = 0usize;
    while i < cs.len() {
        match cs[i] {
            '*' => re.push_str(".*"),
            '?' => re.push('.'),
            '[' => {
                re.push('[');
                i += 1;
                if i < cs.len() && (cs[i] == '!' || cs[i] == '^') {
                    re.push('^');
                    i += 1;
                }
                while i < cs.len() && cs[i] != ']' {
                    re.push_str(&regex::escape(&cs[i].to_string()));
                    i += 1;
                }
                re.push(']');
            }
            c => re.push_str(&regex::escape(&c.to_string())),
        }
        i += 1;
    }
    re.push_str("\\z");
    Regex::new(&re).map(|r| r.is_match(name)).unwrap_or(false)
}

fn walk_rel(root: &Path, dir: &Path, skip_vcs: bool, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut ents: Vec<_> = rd.flatten().collect();
    ents.sort_by_key(|e| e.file_name());
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for e in ents {
        let name = e.file_name().to_string_lossy().into_owned();
        let ft = match e.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if ft.is_symlink() {
            if !ft.is_dir() {
                files.push(e.path());
            }
            continue;
        }
        if ft.is_dir() {
            if skip_vcs && (name == "CVS" || name == ".git") {
                continue;
            }
            dirs.push(e.path());
        } else {
            files.push(e.path());
        }
    }
    for f in files {
        if let Ok(rel) = f.strip_prefix(root) {
            out.push(rel_slash(rel));
        }
    }
    for d in dirs {
        walk_rel(root, &d, skip_vcs, out);
    }
}

fn rel_slash(path: &Path) -> String {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

pub struct GrepHit {
    pub toolbox: String,
    pub name: String,
    pub rel: String,
    pub line: usize,
    pub text: String,
}

pub fn grep(
    objects: &[SoftwareObject],
    pattern: &str,
    ignore_case: bool,
    subdir: Option<&str>,
) -> Result<Vec<GrepHit>> {
    let mut b = regex::RegexBuilder::new(pattern);
    b.case_insensitive(ignore_case);
    let rx = b.build().map_err(|e| Error::new(e.to_string()))?;
    let mut hits = Vec::new();
    for o in objects {
        for rel in o.files() {
            if let Some(sub) = subdir {
                let prefix = format!("{}/", sub.trim_end_matches('/'));
                if !rel.starts_with(&prefix) {
                    continue;
                }
            }
            let path = o.path.join(&rel);
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let mut lines: Vec<&str> = if text.is_empty() {
                Vec::new()
            } else {
                text.split('\n').collect()
            };
            if text.ends_with('\n') {
                lines.pop();
            }
            for (n, line) in lines.iter().enumerate() {
                if rx.is_match(line) {
                    hits.push(GrepHit {
                        toolbox: o.toolbox.clone(),
                        name: o.name.clone(),
                        rel: rel.clone(),
                        line: n + 1,
                        text: (*line).to_string(),
                    });
                }
            }
        }
    }
    Ok(hits)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjDiff {
    pub only_a: Vec<String>,
    pub only_b: Vec<String>,
    pub changed: Vec<String>,
    pub same: Vec<String>,
}

pub fn compare(a_dir: &Path, b_dir: &Path) -> ObjDiff {
    let fa = file_set(a_dir);
    let fb = file_set(b_dir);
    let mut only_a: Vec<String> = fa.difference(&fb).cloned().collect();
    let mut only_b: Vec<String> = fb.difference(&fa).cloned().collect();
    only_a.sort();
    only_b.sort();
    let mut common: Vec<String> = fa.intersection(&fb).cloned().collect();
    common.sort();
    let mut changed = Vec::new();
    let mut same = Vec::new();
    for f in common {
        let ba = std::fs::read(a_dir.join(&f)).unwrap_or_default();
        let bb = std::fs::read(b_dir.join(&f)).unwrap_or_default();
        if ba == bb {
            same.push(f);
        } else {
            changed.push(f);
        }
    }
    ObjDiff {
        only_a,
        only_b,
        changed,
        same,
    }
}

fn file_set(dir: &Path) -> std::collections::BTreeSet<String> {
    let mut rels = Vec::new();
    walk_rel(dir, dir, true, &mut rels);
    rels.into_iter().collect()
}

pub fn unified(a_dir: &Path, b_dir: &Path, rel: &str) -> String {
    let a = read_lines(&a_dir.join(rel));
    let b = read_lines(&b_dir.join(rel));
    unified_diff(&a, &b, &format!("a/{rel}"), &format!("b/{rel}"))
}

pub fn index_lines(tb: &Path) -> Vec<String> {
    let mut lines = vec!["# type\tname\trelative-path".to_string()];
    for o in list_objects(tb) {
        lines.push(format!(
            "{}\t{}\tobjects/{}/{}",
            o.otype, o.name, o.otype, o.name
        ));
    }
    lines
}

pub fn format_find(objects: &[SoftwareObject]) -> String {
    let mut s = String::new();
    for o in objects {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            o.toolbox,
            o.otype,
            o.name,
            o.path.display()
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toolbox(root: &Path) -> PathBuf {
        let tb = root.join("mytb");
        let specs = [
            (
                "kroutine",
                "kthresh",
                "src/kthresh.c",
                "int main(void) { return THRESH; }\n",
            ),
            (
                "kroutine",
                "kblur",
                "src/kblur.c",
                "int main(void) { return 0; }\n",
            ),
            ("library", "kutil", "src/util.c", "/* THRESH helper */\n"),
        ];
        for (otype, name, rel, body) in specs {
            let p = tb.join("objects").join(otype).join(name).join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        }
        std::fs::write(tb.join("objects/library/kutil/bin.dat"), [0u8, 255, 254]).unwrap();
        std::fs::create_dir_all(tb.join("repos")).unwrap();
        tb
    }

    #[test]
    fn find_grep_diff_index() {
        let root = std::env::temp_dir().join(format!("vr-tb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let tb = toolbox(&root);
        let hits = find_objects(std::slice::from_ref(&tb), "k*", Some("kroutine"));
        assert_eq!(
            hits.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(),
            vec!["kblur", "kthresh"]
        );
        assert!(find_objects(std::slice::from_ref(&tb), "nope", None).is_empty());
        let lines = index_lines(&tb);
        assert_eq!(
            &lines[1..],
            [
                "kroutine\tkblur\tobjects/kroutine/kblur",
                "kroutine\tkthresh\tobjects/kroutine/kthresh",
                "library\tkutil\tobjects/library/kutil",
            ]
        );
        let g = grep(
            &find_objects(std::slice::from_ref(&tb), "*", None),
            "thresh",
            true,
            Some("src"),
        )
        .unwrap();
        let rendered: Vec<String> = g
            .iter()
            .map(|h| format!("{}/{}/{}:{}:{}", h.toolbox, h.name, h.rel, h.line, h.text))
            .collect();
        let joined = rendered.join("\n");
        assert!(joined.contains("mytb/kthresh/src/kthresh.c:1:"));
        assert!(joined.contains("mytb/kutil/src/util.c:1:"));
        assert!(!joined.contains("bin.dat"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
