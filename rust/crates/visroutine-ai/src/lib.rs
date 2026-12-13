// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: the visroutine man/whatis text this crate generates from catalog.rs,
// and the public notes on VIFF/GDBM and toolbox layout. Suggestions are text.
// This crate does not run tools, write files, or parse KRI-modified headers.

//! visroutine advisory features. Each one returns a proposal a person must
//! approve. With AI disabled, these functions return [`AiError::Disabled`]
//! and do not call a model.

#![forbid(unsafe_code)]

use std::path::Path;
use std::sync::Arc;

use ai_access::backend::ChatBackend;
use ai_access::chat::run_chat;
use ai_access::config::AiConfig;
use ai_access::error::AiError;
use ai_access::proposal::Proposal;
use ai_access::tools::{Tool, ToolRegistry};
use serde_json::{json, Value};
use visroutine::catalog::{self, ToolInfo};
use visroutine::kgdbm;
use visroutine::mkproto::find_prototypes;

pub const SYSTEM_PROMPT: &str = "\
You answer questions about visroutine, a clean-room set of command-line utilities. \
You are advisory and read-only. You never run commands, never write files, and never change anything. \
A human approves every action. You may suggest commands as text only. \
Use only the facts JSON. Do not invent flags, file contents, or results. \
If you are unsure, say so.";

pub fn find_tools(query: &str) -> Vec<Value> {
    let tokens = tokens(query);
    let mut scored: Vec<(usize, &ToolInfo, Vec<String>)> = Vec::new();
    for tool in catalog::tools() {
        let page = catalog::man_page(tool).to_lowercase();
        let whatis = catalog::whatis_line(tool).to_lowercase();
        let mut score = 0usize;
        let mut matched_flags = Vec::new();
        for tok in &tokens {
            if page.contains(tok) || whatis.contains(tok) {
                score += 2;
            }
            for flag in tool.flags {
                let blob = format!("{} {}", flag.form, flag.help).to_lowercase();
                if blob.contains(tok) && !matched_flags.contains(&flag.form.to_string()) {
                    matched_flags.push(flag.form.to_string());
                    score += 1;
                }
            }
        }
        if score > 0 {
            scored.push((score, tool, matched_flags));
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(b.1.name)));
    scored
        .into_iter()
        .map(|(score, tool, flags)| {
            let shown = if flags.is_empty() {
                tool.flags
                    .iter()
                    .map(|f| f.form.to_string())
                    .collect::<Vec<_>>()
            } else {
                flags
            };
            json!({
                "tool": tool.name,
                "whatis": catalog::whatis_line(tool),
                "flags": shown,
                "suggested_command": catalog::suggested_command(tool),
                "score": score,
            })
        })
        .collect()
}

fn tokens(query: &str) -> Vec<String> {
    let stop = [
        "which",
        "what",
        "visroutine",
        "tool",
        "tools",
        "does",
        "do",
        "the",
        "a",
        "an",
        "with",
        "for",
        "of",
        "to",
        "and",
        "or",
        "how",
        "is",
        "me",
        "please",
        "flag",
        "flags",
    ];
    query
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 3)
        .map(|w| {
            let mut s = w.to_lowercase().replace("color", "colour");
            if s.ends_with('s') && s.len() > 4 {
                s.pop();
            }
            s
        })
        .filter(|w| !stop.contains(&w.as_str()))
        .collect()
}

pub fn explain_text(kind: &str, text: &str) -> Value {
    match kind {
        "mkproto" => {
            let protos = find_prototypes(text, true);
            json!({
                "kind": "mkproto",
                "prototypes": protos,
                "note": "ANSI prototypes derived from the pasted C text. Nothing was compiled.",
                "suggested_command": "visroutine mkproto -s <file.c>",
            })
        }
        "eps" | "postscript" => explain_eps(text),
        "gdbm" | "kdbm" | "viff" => explain_gdbm_text(text),
        other => json!({
            "kind": other,
            "error": "kind must be mkproto, eps, or gdbm",
        }),
    }
}

fn explain_eps(text: &str) -> Value {
    let mut title = String::new();
    let mut bbox = String::new();
    let mut eps = false;
    let mut image = false;
    let mut colorimage = false;
    let mut showpage = false;
    for line in text.lines().take(80) {
        if line.starts_with("%!PS-Adobe-3.0 EPSF-3.0") {
            eps = true;
        }
        if let Some(rest) = line.strip_prefix("%%Title:") {
            title = rest.trim().to_string();
        }
        if let Some(rest) = line.strip_prefix("%%BoundingBox:") {
            bbox = rest.trim().to_string();
        }
        if line.trim() == "image" {
            image = true;
        }
        if line.contains("colorimage") {
            colorimage = true;
        }
        if line.trim() == "showpage" {
            showpage = true;
        }
    }
    json!({
        "kind": "eps",
        "epsf": eps,
        "title": title,
        "bounding_box": bbox,
        "operator": if colorimage { "colorimage" } else if image { "image" } else { "" },
        "showpage": showpage,
        "note": "Header fields only. ipostscr writes EPS; it does not render it. Nothing was run.",
        "suggested_command": "visroutine ipostscr -i <image> -o <file.eps> -w <inches>",
    })
}

fn explain_gdbm_text(text: &str) -> Value {
    if text.as_bytes().contains(&0) || !text.is_ascii() {
        return json!({
            "kind": "gdbm",
            "parsed": false,
            "note": "This is not a kgdbm_dump listing. A standard GNU gdbm file can be inspected with the suggested command. KRI-modified headers are not documented and are not parsed.",
            "suggested_command": "visroutine kgdbm_dump -i <file>",
        });
    }
    let mut rows = Vec::new();
    for line in text.lines() {
        if let Some((label, rest)) = line.split_once('\t') {
            rows.push(json!({"label": label, "summary": rest}));
        }
    }
    if rows.is_empty() {
        return json!({
            "kind": "gdbm",
            "parsed": false,
            "note": "No dump lines were found. KRI-modified headers are not documented and are not parsed.",
            "suggested_command": "visroutine kgdbm_dump -i <file>",
        });
    }
    let _ = kgdbm::parse_key(b"value::");
    json!({
        "kind": "gdbm",
        "parsed": true,
        "rows": rows,
        "note": "These rows are from a text dump. The binary container was not opened.",
        "suggested_command": "visroutine kgdbm_dump -i <file>",
    })
}

pub fn identify_path(path: &Path) -> Value {
    if path.is_dir() {
        let objects = path.join("objects");
        let known = ["kroutine", "xvroutine", "pane", "library", "script"];
        let hit = known.iter().any(|t| objects.join(t).is_dir());
        if hit {
            let p = path.display().to_string();
            return json!({
                "format": "workspace",
                "note": "Directory layout matches a toolbox of software objects.",
                "suggested_commands": [
                    format!("visroutine kfindobj -tb {p} -name '*'"),
                    format!("visroutine kgentbindex -tb {p}"),
                ],
                "executed": false,
            });
        }
    }
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "viff" || name.ends_with(".viff") {
        return gdbm_suggestion("viff", path);
    }
    if matches!(ext.as_str(), "gdbm" | "kdbm" | "db") {
        return gdbm_suggestion("kdbm", path);
    }
    let magic = std::fs::read(path).unwrap_or_default();
    let head = magic.get(..magic.len().min(16)).unwrap_or(&[]);
    if head.starts_with(b"%!PS") {
        return json!({
            "format": "postscript",
            "note": "DSC/EPS header. visroutine ipostscr writes PostScript; it does not inspect an existing file by running a renderer.",
            "suggested_commands": [
                format!("visroutine ai explain --kind eps {}", path.display()),
            ],
            "executed": false,
        });
    }
    if head.starts_with(b"\x93NUMPY") {
        return json!({
            "format": "npy",
            "note": "NumPy .npy array. kmsquish collapses a map; kautocolor builds a colour map.",
            "suggested_commands": [
                format!("visroutine kmsquish -i {} -o <out.npy> -method ave", path.display()),
                format!("visroutine kautocolor -i {} -o <out.npy> -method grey", path.display()),
            ],
            "executed": false,
        });
    }
    if name.ends_with(".c") || name.ends_with(".h") {
        return json!({
            "format": "c-source",
            "note": "C source. mkproto prints ANSI prototypes.",
            "suggested_commands": [format!("visroutine mkproto -s {}", path.display())],
            "executed": false,
        });
    }
    json!({
        "format": "unknown",
        "note": "Not a toolbox directory, VIFF/KDBM name, EPS header, or .npy file. If it is a GDBM container, the inspection command is below. KRI-modified headers are not documented and are not parsed.",
        "suggested_commands": [format!("visroutine kgdbm_dump -i {}", path.display())],
        "executed": false,
    })
}

fn gdbm_suggestion(format: &str, path: &Path) -> Value {
    json!({
        "format": format,
        "note": "VIFF in the 2.x notes is the GDBM keyword container (later called GDBM). kgdbm_dump opens standard GNU gdbm only. KRI-modified headers are not documented and are not parsed. This identifier did not read records.",
        "suggested_commands": [format!("visroutine kgdbm_dump -i {}", path.display())],
        "executed": false,
    })
}

pub fn registry() -> ToolRegistry {
    let mut reg = ToolRegistry::default();
    let _ = reg.register(Tool::read_only(
        "find_tool",
        "Which visroutine tool and flags match a question. Returns text suggestions and does not run them.",
        json!({"type": "object", "properties": {"query": {"type": "string"}}, "required": ["query"]}),
        |args| {
            let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            Ok(json!({"matches": find_tools(q), "executed": false}))
        },
    ));
    let _ = reg.register(Tool::read_only(
        "explain_output",
        "Explain mkproto prototypes, an EPS/PostScript header, or a GDBM dump listing. Does not run tools.",
        json!({"type": "object", "properties": {"kind": {"type": "string"}, "text": {"type": "string"}}, "required": ["kind", "text"]}),
        |args| {
            let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let text = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
            Ok(explain_text(kind, text))
        },
    ));
    let _ = reg.register(Tool::read_only(
        "identify_input",
        "Identify a VIFF, KDBM, or workspace-style path and suggest an inspection command. Does not run it.",
        json!({"type": "object", "properties": {"path": {"type": "string"}}, "required": ["path"]}),
        |args| {
            let p = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            Ok(identify_path(Path::new(p)))
        },
    ));
    reg
}

fn draft(
    cfg: &AiConfig,
    backend: &dyn ChatBackend,
    kind: &str,
    facts: Value,
    commands: Vec<String>,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    let user = format!(
        "Write a short answer for a person. Use only these facts:\n{facts}\n\
         Suggested commands, as text only, not actions:\n{}\n\
         Do not claim that any command was run.",
        commands.join("\n")
    );
    let reg = registry();
    let turn = run_chat(
        backend,
        &reg,
        &cfg.model,
        SYSTEM_PROMPT,
        &user,
        facts,
        kind,
        None,
        &cfg.secrets(),
    )?;
    let mut proposal = turn.proposal;
    for cmd in commands {
        if !proposal.suggestions.iter().any(|s| s == &cmd) {
            proposal.suggestions.push(cmd);
        }
    }
    proposal.applied = false;
    proposal.requires_human_approval = true;
    Ok(proposal)
}

pub fn advise_find(
    cfg: &AiConfig,
    query: &str,
    backend: &dyn ChatBackend,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    let matches = find_tools(query);
    let commands: Vec<String> = matches
        .iter()
        .filter_map(|m| {
            m.get("suggested_command")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .take(3)
        .collect();
    let facts = json!({"query": query, "matches": matches, "executed": false});
    draft(cfg, backend, "tool_finder", facts, commands)
}

pub fn advise_explain(
    cfg: &AiConfig,
    kind: &str,
    text: &str,
    backend: &dyn ChatBackend,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    let facts = explain_text(kind, text);
    let commands = facts
        .get("suggested_command")
        .and_then(|v| v.as_str())
        .map(|s| vec![s.to_string()])
        .unwrap_or_default();
    draft(cfg, backend, "output_explainer", facts, commands)
}

pub fn advise_identify(
    cfg: &AiConfig,
    path: &Path,
    backend: &dyn ChatBackend,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    let facts = identify_path(path);
    let commands = facts
        .get("suggested_commands")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    draft(cfg, backend, "format_identification", facts, commands)
}

pub fn load_config() -> Result<AiConfig, AiError> {
    AiConfig::from_env()
}

fn live(cfg: &AiConfig) -> Result<ai_access::backend::OpenAiCompatible, AiError> {
    ai_access::backend::OpenAiCompatible::new(
        cfg.base_url.clone(),
        cfg.api_key().map(|s| s.to_string()),
        cfg.allow_remote,
    )
}

pub fn find_live(cfg: &AiConfig, query: &str) -> Result<String, AiError> {
    let backend = live(cfg)?;
    Ok(proposal_json(&advise_find(cfg, query, &backend)?))
}

pub fn explain_live(cfg: &AiConfig, kind: &str, text: &str) -> Result<String, AiError> {
    let backend = live(cfg)?;
    Ok(proposal_json(&advise_explain(cfg, kind, text, &backend)?))
}

pub fn identify_live(cfg: &AiConfig, path: &Path) -> Result<String, AiError> {
    let backend = live(cfg)?;
    Ok(proposal_json(&advise_identify(cfg, path, &backend)?))
}

pub fn proposal_json(p: &Proposal) -> String {
    serde_json::to_string(p).unwrap_or_else(|_| "{}".into())
}

pub fn serve(cfg: &AiConfig) -> Result<(), AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    cfg.validate()?;
    let token = cfg
        .http_token()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ai_access::msg_err("refusing to listen without VISROUTINE_AI_HTTP_TOKEN"))?
        .to_string();
    let backend = Arc::new(ai_access::backend::OpenAiCompatible::new(
        cfg.base_url.clone(),
        cfg.api_key().map(|s| s.to_string()),
        cfg.allow_remote,
    )?);
    let state = Arc::new(ai_access::server::AppState {
        registry: registry(),
        token_hash: ai_access::server::token_hash(&token),
        backend,
        model: cfg.model.clone(),
        system: SYSTEM_PROMPT.into(),
        audit: ai_access::audit::AuditLog::new(&cfg.audit_path, cfg.secrets()),
        secrets: cfg.secrets(),
    });
    let rt = tokio::runtime::Runtime::new().map_err(|e| ai_access::msg_err(e.to_string()))?;
    rt.block_on(ai_access::server::serve(cfg, state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ai_access::backend::{ChatBackend, MockBackend};

    struct Counting {
        inner: MockBackend,
        hits: std::sync::atomic::AtomicUsize,
    }

    impl ChatBackend for Counting {
        fn complete(
            &self,
            req: &ai_access::backend::ChatRequest,
        ) -> Result<ai_access::backend::ChatResponse, AiError> {
            self.hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.inner.complete(req)
        }
    }

    fn enabled() -> AiConfig {
        let mut cfg = AiConfig::disabled();
        cfg.enabled = true;
        cfg.base_url = "http://127.0.0.1:9/v1".into();
        cfg.model = "mock".into();
        cfg.http_bind = "127.0.0.1:9".into();
        cfg
    }

    #[test]
    fn finder_names_mkproto_and_ipostscr_from_man_text() {
        let protos = find_tools("which tool prints ANSI prototypes");
        assert_eq!(protos[0]["tool"], "mkproto");
        assert!(protos[0]["flags"].to_string().contains("-s"));
        assert!(protos[0]["suggested_command"]
            .as_str()
            .unwrap()
            .starts_with("visroutine mkproto"));
        let eps = find_tools("encapsulated postscript EPS inches");
        assert_eq!(eps[0]["tool"], "ipostscr");
        assert!(eps[0]["suggested_command"]
            .as_str()
            .unwrap()
            .contains("ipostscr"));
    }

    #[test]
    fn explain_and_identify_do_not_run_or_write() {
        let cfg = enabled();
        let backend = Counting {
            inner: MockBackend::new("Draft only. A person decides."),
            hits: std::sync::atomic::AtomicUsize::new(0),
        };
        let dir = std::env::temp_dir().join(format!("vr-ai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("objects/kroutine/demo")).unwrap();
        std::fs::write(dir.join("sample.viff"), b"not-a-documented-header").unwrap();
        std::fs::write(dir.join("sample.kdbm"), b"\x00\x01kri-header").unwrap();
        let before = std::fs::read_dir(&dir).unwrap().count();
        let id = advise_identify(&cfg, &dir, &backend).unwrap();
        assert!(id.requires_human_approval);
        assert!(!id.applied);
        assert_eq!(id.facts["format"], "workspace");
        assert!(id.facts["executed"] == false);
        let viff = identify_path(&dir.join("sample.viff"));
        assert_eq!(viff["format"], "viff");
        assert!(viff["note"].as_str().unwrap().contains("not parsed"));
        assert!(viff["suggested_commands"][0]
            .as_str()
            .unwrap()
            .contains("kgdbm_dump"));
        assert_eq!(viff["executed"], false);
        let kdbm = identify_path(&dir.join("sample.kdbm"));
        assert_eq!(kdbm["format"], "kdbm");
        assert!(kdbm["note"].as_str().unwrap().contains("not documented"));
        let explained = advise_explain(
            &cfg,
            "mkproto",
            "int old(a)\nint a;\n{ return a; }\n",
            &backend,
        )
        .unwrap();
        assert!(explained.facts["prototypes"]
            .to_string()
            .contains("int old(int a);"));
        assert!(!explained.applied);
        let eps = explain_text(
            "eps",
            "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 144 108\nimage\n",
        );
        assert_eq!(eps["bounding_box"], "0 0 144 108");
        assert_eq!(eps["operator"], "image");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), before);
        assert!(backend.hits.load(std::sync::atomic::Ordering::SeqCst) >= 1);
        let off = AiConfig::disabled();
        let err = advise_find(&off, "prototypes", &backend).unwrap_err();
        assert!(matches!(err, AiError::Disabled));
        let hits = backend.hits.load(std::sync::atomic::Ordering::SeqCst);
        let _ = advise_find(&off, "prototypes", &backend);
        assert_eq!(backend.hits.load(std::sync::atomic::Ordering::SeqCst), hits);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mcp_tools_are_read_only() {
        let reg = registry();
        let listed = reg.list();
        assert!(listed.iter().all(|t| t["read_only"] == true));
        let v = reg
            .call("find_tool", json!({"query": "whatis index man"}))
            .unwrap();
        assert_eq!(v["matches"][0]["tool"], "kgenwhatis");
        assert_eq!(v["executed"], false);
    }
}
