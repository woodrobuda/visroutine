// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D7/D8 section 5, D10, D11, D14 (man(7) macros).
// Spec: docs/cleanroom/kgenman.md

use crate::error::{Error, Result};

#[derive(Clone, Debug, Default)]
pub struct ManOpt {
    pub flag: String,
    pub arg: Option<String>,
    pub required: bool,
    pub help: String,
}

#[derive(Clone, Debug)]
pub struct ManMeta {
    pub name: String,
    pub binary: Option<String>,
    pub short_description: String,
    pub description: Option<String>,
    pub toolbox: String,
    pub options: Vec<ManOpt>,
    pub category: Option<String>,
    pub subcategory: Option<String>,
    pub author: Option<String>,
    pub see_also: Vec<String>,
}

impl ManMeta {
    pub fn from_toml(text: &str) -> Result<Self> {
        let v: toml::Value = toml::from_str(text).map_err(|e| Error::new(e.to_string()))?;
        let table = v
            .as_table()
            .ok_or_else(|| Error::new("metadata must be a TOML table"))?;
        let name = table
            .get("name")
            .and_then(|x| x.as_str())
            .ok_or_else(|| Error::new("metadata needs a name"))?
            .to_string();
        let binary = table
            .get("binary")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        let short_description = table
            .get("short_description")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let description = table
            .get("description")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        let toolbox = table
            .get("toolbox")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let mut options = Vec::new();
        if let Some(opts) = table.get("options").and_then(|x| x.as_array()) {
            for o in opts {
                let Some(t) = o.as_table() else { continue };
                options.push(ManOpt {
                    flag: t
                        .get("flag")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                    arg: t.get("arg").and_then(|x| x.as_str()).map(|s| s.to_string()),
                    required: t.get("required").and_then(|x| x.as_bool()).unwrap_or(false),
                    help: t
                        .get("help")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }
        let category = table
            .get("category")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        let subcategory = table
            .get("subcategory")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        let author = table
            .get("author")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        let mut see_also = Vec::new();
        if let Some(items) = table.get("see_also").and_then(|x| x.as_array()) {
            for item in items {
                if let Some(s) = item.as_str() {
                    see_also.push(s.to_string());
                }
            }
        }
        Ok(Self {
            name,
            binary,
            short_description,
            description,
            toolbox,
            options,
            category,
            subcategory,
            author,
            see_also,
        })
    }
}

fn esc(s: &str) -> String {
    let s = s.replace('\\', "\\\\").replace('-', "\\-");
    s.split('\n')
        .map(|ln| {
            if ln.starts_with('.') || ln.starts_with('\'') {
                format!("\\&{ln}")
            } else {
                ln.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn generate(meta: &ManMeta, date: Option<&str>) -> String {
    let binary = meta.binary.clone().unwrap_or_else(|| meta.name.clone());
    let date = date.unwrap_or("").to_string();
    let date = if date.is_empty() { today() } else { date };
    let mut out = Vec::new();
    out.push(format!(
        ".TH {} 1 \"{}\" \"{}\" \"Khoros clean-room\"",
        binary.to_uppercase(),
        date,
        esc(&meta.toolbox)
    ));
    out.push(".SH NAME".into());
    out.push(format!(
        "{} \\- {}",
        esc(&binary),
        esc(&meta.short_description)
    ));
    let synopsis = meta
        .options
        .iter()
        .map(|o| {
            let mut piece = format!("\\fB\\-{}\\fR", o.flag);
            if let Some(arg) = &o.arg {
                piece.push_str(&format!(" \\fI{arg}\\fR"));
            }
            if o.required {
                piece
            } else {
                format!("[{piece}]")
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let syn_line = format!("\\fB{}\\fR {synopsis}", esc(&binary));
    out.push(".SH SYNOPSIS".into());
    out.push(syn_line.trim_end().to_string());
    if let Some(desc) = &meta.description {
        if !desc.is_empty() {
            out.push(".SH DESCRIPTION".into());
            out.push(esc(desc));
        }
    }
    if !meta.options.is_empty() {
        out.push(".SH OPTIONS".into());
        for o in &meta.options {
            out.push(".TP".into());
            let mut flag = format!("\\fB\\-{}\\fR", o.flag);
            if let Some(arg) = &o.arg {
                flag.push_str(&format!(" \\fI{arg}\\fR"));
            }
            out.push(flag);
            out.push(esc(&o.help));
        }
    }
    for (sect, key) in [
        ("CATEGORY", meta.category.as_deref()),
        ("SUBCATEGORY", meta.subcategory.as_deref()),
        ("AUTHOR", meta.author.as_deref()),
    ] {
        if let Some(val) = key {
            if !val.is_empty() {
                out.push(format!(".SH {sect}"));
                out.push(esc(val));
            }
        }
    }
    if !meta.see_also.is_empty() {
        out.push(".SH SEE ALSO".into());
        out.push(
            meta.see_also
                .iter()
                .map(|s| format!("{}(1)", esc(s)))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    format!("{}\n", out.join("\n"))
}

fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86400) as i64;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_matches_the_python_fixture() {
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
        assert!(page.starts_with(".TH KTHRESH 1 \"2026-12-04\""));
        assert!(page.contains("kthresh \\- threshold a data object"));
        assert!(page.contains("\\&.dangerous"));
        assert!(page.contains("[\\fB\\-t\\fR \\fIvalue\\fR]"));
    }
}
