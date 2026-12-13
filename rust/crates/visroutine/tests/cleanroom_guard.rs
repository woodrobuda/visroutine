// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// The forbidden path fragments are built by concatenation so this file does
// not itself contain them.

use std::path::Path;

#[test]
fn rust_tree_has_no_private_track_paths() {
    let forbidden = [
        format!("{}{}", "_scratch", "/khoros-src"),
        format!("{}{}", "khoros_geom", "/ktools"),
        format!("{}{}", "khoros-src", "/"),
    ];
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut bad = Vec::new();
    walk(&root, &forbidden, &mut bad);
    assert!(
        bad.is_empty(),
        "files referencing the private source-derived track: {bad:?}"
    );
}

fn walk(dir: &Path, forbidden: &[String], bad: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let path = ent.path();
        let name = ent.file_name().to_string_lossy().into_owned();
        if name == "target" || name == ".git" {
            continue;
        }
        if path.is_dir() {
            walk(&path, forbidden, bad);
            continue;
        }
        let bytes = std::fs::read(&path).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        if forbidden.iter().any(|f| text.contains(f)) {
            bad.push(path.display().to_string());
        }
    }
}
