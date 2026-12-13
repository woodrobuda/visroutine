// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D3 (generic routine interface), D10 (pane objects).
// Spec: docs/cleanroom/kgeneric.md

use std::collections::BTreeMap;
use std::process::Command;

use crate::error::{Error, Result};

pub const PLACEHOLDERS: &[&str] = &["{i1}", "{i2}", "{o1}", "{o2}"];

pub fn split_posix(input: &str) -> Result<Vec<String>> {
    let b = input.as_bytes();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let mut cur = Vec::new();
        while i < b.len() {
            let c = b[i];
            if c.is_ascii_whitespace() {
                break;
            } else if c == b'"' {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' && i + 1 < b.len() {
                        let n = b[i + 1];
                        if matches!(n, b'"' | b'\\' | b'$' | b'`' | b'\n') {
                            if n != b'\n' {
                                cur.push(n);
                            }
                            i += 2;
                            continue;
                        }
                    }
                    cur.push(b[i]);
                    i += 1;
                }
                if i < b.len() && b[i] == b'"' {
                    i += 1;
                }
            } else if c == b'\'' {
                i += 1;
                while i < b.len() && b[i] != b'\'' {
                    cur.push(b[i]);
                    i += 1;
                }
                if i < b.len() {
                    i += 1;
                }
            } else if c == b'\\' {
                i += 1;
                if i < b.len() {
                    if b[i] != b'\n' {
                        cur.push(b[i]);
                    }
                    i += 1;
                }
            } else {
                cur.push(c);
                i += 1;
            }
        }
        out.push(String::from_utf8(cur).map_err(|_| Error::new("command is not utf-8"))?);
    }
    Ok(out)
}

pub fn build_command(template: &str, values: &BTreeMap<String, String>) -> Result<Vec<String>> {
    let argv = split_posix(template)?;
    let mut out = Vec::new();
    for mut tok in argv {
        for (key, val) in values {
            tok = tok.replace(&format!("{{{key}}}"), val);
        }
        out.push(tok);
    }
    let missing: Vec<&str> = out
        .iter()
        .filter(|t| PLACEHOLDERS.iter().any(|ph| t.contains(ph)))
        .map(|s| s.as_str())
        .collect();
    if !missing.is_empty() {
        let shown = missing
            .iter()
            .map(|m| format!("'{m}'"))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(Error::new(format!("unfilled placeholders in: [{shown}]")));
    }
    Ok(out)
}

pub fn run(template: &str, values: &BTreeMap<String, String>, timeout: Option<f64>) -> Result<i32> {
    let cmd = build_command(template, values)?;
    if cmd.is_empty() {
        return Err(Error::new("empty command"));
    }
    let mut child = Command::new(&cmd[0]);
    child.args(&cmd[1..]);
    if let Some(secs) = timeout {
        let mut proc = child.spawn()?;
        let start = std::time::Instant::now();
        loop {
            if let Some(status) = proc.try_wait()? {
                return Ok(status.code().unwrap_or(1));
            }
            if start.elapsed().as_secs_f64() > secs {
                let _ = proc.kill();
                return Err(Error::new("command timed out"));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    let status = child.status()?;
    Ok(status.code().unwrap_or(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitutes_after_split() {
        let mut v = BTreeMap::new();
        v.insert("i1".into(), "in file.txt".into());
        v.insert("o1".into(), "out.txt".into());
        assert_eq!(
            build_command("sort -o {o1} {i1}", &v).unwrap(),
            vec!["sort", "-o", "out.txt", "in file.txt"]
        );
        let mut only = BTreeMap::new();
        only.insert("i1".into(), "x".into());
        assert!(build_command("cat {i1} {i2}", &only).is_err());
        let mut z = BTreeMap::new();
        z.insert("i1".into(), "z".into());
        assert_eq!(
            build_command("echo \"a b\" {i1}", &z).unwrap(),
            vec!["echo", "a b", "z"]
        );
    }
}
