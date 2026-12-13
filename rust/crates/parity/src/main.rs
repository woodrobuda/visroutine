// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
//
// Golden outputs are produced by rust/scripts/gen_goldens.py from the Python
// package. This binary does not modify Python. A mismatch is a fail.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};
use visroutine::array::{self, Array, DType};
use visroutine::ipostscr::{self, PsOptions, Raster};
use visroutine::kautocolor;
use visroutine::kcat;
use visroutine::kgdbm;
use visroutine::kgeneric;
use visroutine::kgenman::ManMeta;
use visroutine::mkproto;
use visroutine::toolbox;

fn main() {
    let root = repo_root();
    let golden_path = root.join("rust/goldens/expected.json");
    let doc: Value = serde_json::from_str(&fs::read_to_string(&golden_path).expect("goldens"))
        .expect("parse goldens");
    let recorded = doc["source_commit"].as_str().unwrap_or("").to_string();
    let mut rows = Vec::new();
    match python_sources_unchanged(&root, &recorded) {
        Ok(note) => rows.push(("source_commit".into(), "match".into(), note)),
        Err(note) => rows.push(("source_commit".into(), "fail".into(), note)),
    }
    let cases = doc["cases"].as_array().cloned().unwrap_or_default();
    for case in &cases {
        let id = case["id"].as_str().unwrap_or("?").to_string();
        let (status, note) = eval_case(case);
        rows.push((id, status, note));
    }
    let matches = rows.iter().filter(|(_, s, _)| s == "match").count();
    let gaps = rows.iter().filter(|(_, s, _)| s == "gap").count();
    let fails = rows.iter().filter(|(_, s, _)| s == "fail").count();
    let mut md = String::new();
    md.push_str("<!-- Copyright 2026 Roy Woods -->\n");
    md.push_str("<!-- SPDX-License-Identifier: Apache-2.0 -->\n");
    md.push_str("<!-- Track: public (clean-room, from manuals) -->\n\n");
    md.push_str("# Parity report\n\n");
    md.push_str("Python in `src/visroutine` is the reference. Golden outputs were generated from that package by `rust/scripts/gen_goldens.py`. ");
    md.push_str(&format!(
        "The Python source commit is `{recorded}`. No git tag was created. \
         The `source_commit` row passes when `src/visroutine` is unchanged \
         between that commit and HEAD, including on a pull-request merge ref.\n\n"
    ));
    md.push_str("Strings, exit codes, EPS/PostScript bodies, prototypes, man pages, and `.npy` bytes are exact. ");
    md.push_str("Floating values use an absolute tolerance of `1e-9`.\n\n");
    md.push_str("| case | status | note |\n|---|---|---|\n");
    for (id, status, note) in &rows {
        md.push_str(&format!(
            "| `{id}` | {status} | {} |\n",
            note.replace('|', "/")
        ));
    }
    md.push_str(&format!(
        "\n**Summary:** {matches} match, {gaps} gap, {fails} fail, {} rows.\n",
        rows.len()
    ));
    let report = root.join("docs/PARITY_REPORT.md");
    fs::create_dir_all(report.parent().unwrap()).ok();
    fs::write(&report, &md).expect("write report");
    println!("{md}");
    if fails > 0 {
        std::process::exit(1);
    }
}

fn eval_case(case: &Value) -> (String, String) {
    let got = run_case(case);
    if let Some(needle) = case.get("expect_error").and_then(|v| v.as_str()) {
        return match got {
            Err(msg) if msg.contains(needle) => {
                ("match".into(), format!("error contains {needle}"))
            }
            Err(msg) => ("fail".into(), format!("error {msg} missing {needle}")),
            Ok(_) => ("fail".into(), "expected an error".into()),
        };
    }
    let got = match got {
        Ok(v) => v,
        Err(msg) => return ("fail".into(), msg),
    };
    if let Some(parts) = case.get("expect_contains").and_then(|v| v.as_array()) {
        let hay = got
            .get("expect_contains")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        for part in parts {
            let p = part.as_str().unwrap_or("");
            if !hay.contains(p) {
                return ("fail".into(), format!("missing {p}"));
            }
        }
    }
    if let Some(parts) = case.get("expect_absent").and_then(|v| v.as_array()) {
        let hay = got
            .get("expect_absent")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        for part in parts {
            let p = part.as_str().unwrap_or("");
            if hay.contains(p) {
                return ("fail".into(), format!("unexpected {p}"));
            }
        }
    }
    if let Some(obj) = case.as_object() {
        for (k, want) in obj {
            if k == "expect_error"
                || k == "expect_contains"
                || k == "expect_absent"
                || !k.starts_with("expect")
            {
                continue;
            }
            let Some(have) = got.get(k) else {
                return ("fail".into(), format!("{k} missing"));
            };
            if let Some(msg) = diff_value(want, have, k) {
                return ("fail".into(), msg);
            }
        }
    }
    ("match".into(), "exact".into())
}

fn diff_value(want: &Value, have: &Value, path: &str) -> Option<String> {
    match (want, have) {
        (Value::Number(a), Value::Number(b)) => {
            let af = a.as_f64().unwrap_or(f64::NAN);
            let bf = b.as_f64().unwrap_or(f64::NAN);
            if (af - bf).abs() <= 1e-9 {
                None
            } else {
                Some(format!("{path}: {af} vs {bf}"))
            }
        }
        (Value::String(a), Value::String(b)) if a == b => None,
        (Value::Bool(a), Value::Bool(b)) if a == b => None,
        (Value::Null, Value::Null) => None,
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                return Some(format!("{path}: len {} vs {}", a.len(), b.len()));
            }
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                if let Some(m) = diff_value(x, y, &format!("{path}[{i}]")) {
                    return Some(m);
                }
            }
            None
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, av) in a {
                match b.get(k) {
                    Some(bv) => {
                        if let Some(m) = diff_value(av, bv, &format!("{path}.{k}")) {
                            return Some(m);
                        }
                    }
                    None => return Some(format!("{path}.{k} missing")),
                }
            }
            None
        }
        _ => Some(format!("{path}: {want} vs {have}")),
    }
}

fn run_case(case: &Value) -> Result<Value, String> {
    match case["op"].as_str().unwrap_or("") {
        "kmsquish" => {
            let arr = array_from_rows(&case["rows"])?;
            let out = visroutine::kmsquish::squish(
                &arr,
                case["method"].as_str().unwrap_or("ave"),
                case["absolute"].as_bool().unwrap_or(false),
            )
            .map_err(|e| e.message)?;
            Ok(json!({"expect": matrix(&out)}))
        }
        "kmsquish_csv" => {
            let arr = array_from_rows(&case["rows"])?;
            let out = visroutine::kmsquish::squish(
                &arr,
                case["method"].as_str().unwrap_or("ave"),
                case["absolute"].as_bool().unwrap_or(false),
            )
            .map_err(|e| e.message)?;
            Ok(json!({"expect": array::savetxt(&out)}))
        }
        "kmsquish_err" => {
            let arr = array_from_rows(&case["rows"])?;
            match visroutine::kmsquish::squish(&arr, case["method"].as_str().unwrap_or(""), false) {
                Ok(_) => Err("no error".into()),
                Err(e) => Err(e.message),
            }
        }
        "npy_squish" => {
            let bytes = unhex(case["input_hex"].as_str().unwrap_or(""));
            let arr = array::load_npy(&bytes).map_err(|e| e.message)?;
            let out =
                visroutine::kmsquish::squish(&arr, case["method"].as_str().unwrap_or("max"), false)
                    .map_err(|e| e.message)?;
            let saved = array::save_npy(&out).map_err(|e| e.message)?;
            Ok(json!({"expect": matrix(&out), "expect_hex": hex(&saved)}))
        }
        "ipostscr" => {
            let raster = raster_from_case(case)?;
            let opt = ps_options(case);
            let (bbox, text) = ipostscr::write_postscript(&raster, &opt).map_err(|e| e.message)?;
            Ok(json!({
                "expect": text,
                "expect_bbox": [bbox.0, bbox.1, bbox.2, bbox.3],
            }))
        }
        "ipostscr_png" => {
            let bytes = b64decode(case["png_b64"].as_str().unwrap_or(""));
            let dir = std::env::temp_dir().join(format!("vr-png-{}", std::process::id()));
            let _ = fs::create_dir_all(&dir);
            let path = dir.join("g.png");
            fs::write(&path, bytes).map_err(|e| e.to_string())?;
            let raster = ipostscr::load_raster(&path).map_err(|e| e.message)?;
            let opt = PsOptions {
                width_in: case.get("width_in").and_then(|v| v.as_f64()),
                ..PsOptions::default()
            };
            let (_b, text) = ipostscr::write_postscript(&raster, &opt).map_err(|e| e.message)?;
            Ok(json!({"expect": text}))
        }
        "mkproto" => {
            let lines = mkproto::find_prototypes(
                case["src"].as_str().unwrap_or(""),
                case["static"].as_bool().unwrap_or(false),
            );
            Ok(json!({"expect": lines}))
        }
        "kgdbm" => {
            let mut recs = Vec::new();
            for pair in case["records"].as_array().unwrap_or(&Vec::new()) {
                let k = unhex(pair[0].as_str().unwrap_or(""));
                let v = unhex(pair[1].as_str().unwrap_or(""));
                recs.push((k, v));
            }
            let text = kgdbm::format_dump(
                &kgdbm::entries(&recs),
                case["little"].as_bool().unwrap_or(false),
                case["max_bytes"].as_u64().unwrap_or(32) as usize,
            );
            Ok(json!({"expect": text}))
        }
        "kautocolor" => {
            let arr = typed_array(case)?;
            let colored = kautocolor::autocolor(
                &arr,
                case["method"].as_str().unwrap_or("grey"),
                case["levels"].as_u64().unwrap_or(256) as usize,
            )
            .map_err(|e| e.message)?;
            let rgb = kautocolor::apply_shaped(&colored);
            let saved = array::save_npy(&rgb).map_err(|e| e.message)?;
            let cmap: Vec<Vec<u8>> = colored.cmap.iter().map(|c| c.to_vec()).collect();
            Ok(json!({
                "expect_index": nest_i32(&colored.index, &colored.index_shape),
                "expect_cmap": cmap,
                "expect_shape": rgb.shape,
                "expect_hex": hex(&saved),
            }))
        }
        "kautocolor_map" => {
            let cmap = kautocolor::make_map(
                case["n"].as_u64().unwrap_or(1) as usize,
                case["method"].as_str().unwrap_or("rainbow"),
            )
            .map_err(|e| e.message)?;
            let rows: Vec<Vec<u8>> = cmap.iter().map(|c| c.to_vec()).collect();
            Ok(json!({"expect": rows}))
        }
        "kcat_order" => {
            let dir = temp_tree("kcat", &files_of(case)?)?;
            let pat = dir.join("frame*.viff").to_string_lossy().into_owned();
            let seq = kcat::sequence(&[pat], case["reverse"].as_bool().unwrap_or(false));
            let names: Vec<String> = seq
                .iter()
                .map(|p| {
                    Path::new(p)
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            Ok(json!({"expect_names": names}))
        }
        "kcat_steps" => {
            let files: Vec<String> = case["files"]
                .as_array()
                .unwrap_or(&Vec::new())
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let steps = kcat::steps(
                &files,
                case["loops"].as_i64().unwrap_or(1) as i32,
                case["bounce"].as_bool().unwrap_or(false),
            );
            Ok(json!({"expect": steps}))
        }
        "kgeneric_build" => {
            let mut vals = std::collections::BTreeMap::new();
            if let Some(obj) = case["values"].as_object() {
                for (k, v) in obj {
                    vals.insert(k.clone(), v.as_str().unwrap_or("").to_string());
                }
            }
            let argv = kgeneric::build_command(case["template"].as_str().unwrap_or(""), &vals)
                .map_err(|e| e.message)?;
            Ok(json!({"expect": argv}))
        }
        "kgeneric_err" => {
            let mut vals = std::collections::BTreeMap::new();
            if let Some(obj) = case["values"].as_object() {
                for (k, v) in obj {
                    vals.insert(k.clone(), v.as_str().unwrap_or("").to_string());
                }
            }
            match kgeneric::build_command(case["template"].as_str().unwrap_or(""), &vals) {
                Ok(_) => Err("no error".into()),
                Err(e) => Err(e.message),
            }
        }
        "kgenman" => {
            let meta =
                ManMeta::from_toml(case["toml"].as_str().unwrap_or("")).map_err(|e| e.message)?;
            let page = visroutine::kgenman::generate(&meta, case["date"].as_str());
            Ok(json!({"expect": page}))
        }
        "kgenwhatis" => {
            let dir = temp_tree("whatis", &files_of(case)?)?;
            let lines = visroutine::kgenwhatis::scan(&[dir]);
            Ok(json!({"expect": lines}))
        }
        "kfind" => {
            let dir = temp_tree("find", &files_of(case)?)?;
            let tb = dir.join("mytb");
            let hits = toolbox::find_objects(
                &[tb],
                case["name"].as_str().unwrap_or("*"),
                case["type"].as_str(),
            );
            let names: Vec<String> = hits.iter().map(|o| o.name.clone()).collect();
            let code = if hits.is_empty() { 1 } else { 0 };
            Ok(json!({"expect_names": names, "expect_code": code}))
        }
        "kindex" => {
            let dir = temp_tree("index", &files_of(case)?)?;
            let lines = toolbox::index_lines(&dir.join("mytb"));
            Ok(json!({"expect": lines}))
        }
        "kgrep" => {
            let dir = temp_tree("grep", &files_of(case)?)?;
            let objs = toolbox::find_objects(&[dir.join("mytb")], "*", None);
            let hits = toolbox::grep(
                &objs,
                case["pattern"].as_str().unwrap_or(""),
                case["ignore_case"].as_bool().unwrap_or(false),
                case["subdir"].as_str(),
            )
            .map_err(|e| e.message)?;
            let mut text = String::new();
            for h in &hits {
                text.push_str(&format!(
                    "{}/{}/{}:{}:{}\n",
                    h.toolbox, h.name, h.rel, h.line, h.text
                ));
            }
            let code = if hits.is_empty() { 1 } else { 0 };
            Ok(json!({
                "expect_code": code,
                "expect_contains": text,
                "expect_absent": text,
            }))
        }
        "kdiff" => {
            let a_files = obj_files(&case["a"])?;
            let b_files = obj_files(&case["b"])?;
            let dir = std::env::temp_dir().join(format!(
                "vr-diff-{}-{}",
                std::process::id(),
                case["id"].as_str().unwrap_or("x")
            ));
            let _ = fs::remove_dir_all(&dir);
            let a = dir.join("a");
            let b = dir.join("b");
            write_files(&a, &a_files)?;
            write_files(&b, &b_files)?;
            let diff = toolbox::compare(&a, &b);
            let show = case["show_diff"].as_bool().unwrap_or(false);
            let mut blob = String::new();
            if show {
                for f in &diff.changed {
                    blob.push_str(&toolbox::unified(&a, &b, f));
                }
            }
            let code =
                if diff.only_a.is_empty() && diff.only_b.is_empty() && diff.changed.is_empty() {
                    0
                } else {
                    1
                };
            Ok(json!({
                "expect_only_a": diff.only_a,
                "expect_only_b": diff.only_b,
                "expect_changed": diff.changed,
                "expect_same": diff.same,
                "expect_code": code,
                "expect_diff": blob,
            }))
        }
        "cli" => {
            let args: Vec<String> = case["args"]
                .as_array()
                .unwrap_or(&Vec::new())
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let out = visroutine_cli::invoke(case["argv0"].as_str().unwrap_or("visroutine"), &args);
            Ok(json!({"expect_code": out.code, "expect_stdout": out.stdout}))
        }
        other => Err(format!("unknown op {other}")),
    }
}

fn array_from_rows(v: &Value) -> Result<Array, String> {
    let rows = v.as_array().ok_or("rows")?;
    let mut data = Vec::new();
    for row in rows {
        let cols = row.as_array().ok_or("row")?;
        data.push(
            cols.iter()
                .map(|n| n.as_f64().unwrap_or(0.0))
                .collect::<Vec<_>>(),
        );
    }
    Array::from_rows(&data).map_err(|e| e.message)
}

fn nest_i32(data: &[i32], shape: &[usize]) -> Value {
    match shape {
        [n] if *n == data.len() => json!(data),
        [_, cols] => {
            let rows: Vec<Vec<i32>> = data.chunks(*cols).map(|c| c.to_vec()).collect();
            json!(rows)
        }
        _ => json!(data),
    }
}

fn matrix(arr: &Array) -> Vec<Vec<f64>> {
    let cols = *arr.shape.last().unwrap_or(&1);
    arr.values.chunks(cols).map(|c| c.to_vec()).collect()
}

fn raster_from_case(case: &Value) -> Result<Raster, String> {
    let shape: Vec<usize> = case["shape"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|v| v.as_u64().unwrap_or(0) as usize)
        .collect();
    let values: Vec<f64> = case["values"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|v| v.as_f64().unwrap_or(0.0))
        .collect();
    let (h, w, c) = match shape.as_slice() {
        [h, w] => (*h, *w, 1usize),
        [h, w, c] => (*h, *w, *c),
        _ => return Err("bad image shape".into()),
    };
    if case["dtype"].as_str() == Some("u8") {
        let bytes: Vec<u8> = values.iter().map(|v| *v as u8).collect();
        return Ok(Raster::gray_u8(h, w, bytes).with_channels(c));
    }
    Ok(Raster {
        height: h,
        width: w,
        channels: c,
        samples: values,
        u8_samples: None,
    })
}

fn ps_options(case: &Value) -> PsOptions {
    PsOptions {
        width_in: case.get("width_in").and_then(|v| v.as_f64()),
        height_in: case.get("height_in").and_then(|v| v.as_f64()),
        x_off_in: case.get("x_off_in").and_then(|v| v.as_f64()).unwrap_or(0.0),
        y_off_in: case.get("y_off_in").and_then(|v| v.as_f64()).unwrap_or(0.0),
        eps: case.get("eps").and_then(|v| v.as_bool()).unwrap_or(true),
        invert: case
            .get("invert")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        title: "ipostscr output".into(),
    }
}

fn typed_array(case: &Value) -> Result<Array, String> {
    let shape: Vec<usize> = case["shape"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|v| v.as_u64().unwrap_or(0) as usize)
        .collect();
    let values: Vec<f64> = case["values"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|v| v.as_f64().unwrap_or(0.0))
        .collect();
    if case["dtype"].as_str() == Some("i64") {
        let ints = values.iter().map(|v| *v as i64).collect();
        return Ok(Array {
            shape,
            dtype: DType::I64,
            values,
            ints: Some(ints),
        });
    }
    Array::f64(shape, values).map_err(|e| e.message)
}

struct FileBody {
    rel: String,
    bytes: Vec<u8>,
}

fn files_of(case: &Value) -> Result<Vec<FileBody>, String> {
    let obj = case["files"].as_object().ok_or("files")?;
    let kinds = case.get("kinds").and_then(|v| v.as_object());
    let mut out = Vec::new();
    for (rel, val) in obj {
        let text = val.as_str().unwrap_or("");
        let b64 = kinds.and_then(|k| k.get(rel)).and_then(|v| v.as_str()) == Some("b64");
        let bytes = if b64 {
            b64decode(text)
        } else {
            text.as_bytes().to_vec()
        };
        out.push(FileBody {
            rel: rel.clone(),
            bytes,
        });
    }
    Ok(out)
}

fn obj_files(v: &Value) -> Result<Vec<FileBody>, String> {
    let obj = v.as_object().ok_or("tree")?;
    Ok(obj
        .iter()
        .map(|(rel, val)| FileBody {
            rel: rel.clone(),
            bytes: val.as_str().unwrap_or("").as_bytes().to_vec(),
        })
        .collect())
}

fn temp_tree(kind: &str, files: &[FileBody]) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join(format!("vr-{kind}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write_files(&dir, files)?;
    Ok(dir)
}

fn write_files(root: &Path, files: &[FileBody]) -> Result<(), String> {
    for f in files {
        let path = root.join(&f.rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(path, &f.bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn unhex(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    (0..bytes.len() / 2)
        .map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap_or(0))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 0xf) as usize] as char);
    }
    s
}

fn b64decode(input: &str) -> Vec<u8> {
    fn val(c: u8) -> u8 {
        match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        }
    }
    let bytes: Vec<u8> = input
        .bytes()
        .filter(|c| !c.is_ascii_whitespace() && *c != b'=')
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let n = ((val(bytes[i]) as u32) << 18)
            | ((val(bytes[i + 1]) as u32) << 12)
            | ((val(bytes[i + 2]) as u32) << 6)
            | val(bytes[i + 3]) as u32;
        out.push((n >> 16) as u8);
        out.push((n >> 8) as u8);
        out.push(n as u8);
        i += 4;
    }
    let rest = bytes.len() - i;
    if rest == 2 {
        let n = ((val(bytes[i]) as u32) << 18) | ((val(bytes[i + 1]) as u32) << 12);
        out.push((n >> 16) as u8);
    } else if rest == 3 {
        let n = ((val(bytes[i]) as u32) << 18)
            | ((val(bytes[i + 1]) as u32) << 12)
            | ((val(bytes[i + 2]) as u32) << 6);
        out.push((n >> 16) as u8);
        out.push((n >> 8) as u8);
    }
    out
}

/// Paths the goldens are generated from. A later commit is fine when these
/// are unchanged. HEAD itself is not required to equal the recorded SHA.
const PYTHON_SOURCE_PATHS: &[&str] = &["src/visroutine"];

fn python_sources_unchanged(root: &Path, recorded: &str) -> Result<String, String> {
    if recorded.is_empty() {
        return Err("recorded source commit is empty".into());
    }
    let mut args = vec!["diff", "--quiet", recorded, "HEAD", "--"];
    args.extend(PYTHON_SOURCE_PATHS.iter().copied());
    let out = Command::new("git")
        .args(&args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git diff failed to start: {e}"))?;
    if out.status.success() {
        return Ok(format!(
            "Python sources unchanged since {recorded} ({})",
            PYTHON_SOURCE_PATHS.join(", ")
        ));
    }
    if out.status.code() == Some(1) {
        let names = changed_python_paths(root, recorded);
        return Err(format!("Python sources differ from {recorded}: {names}"));
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(format!(
        "cannot compare {recorded} to HEAD (fetch full history): {err}"
    ))
}

fn changed_python_paths(root: &Path, recorded: &str) -> String {
    let mut args = vec!["diff", "--name-only", recorded, "HEAD", "--"];
    args.extend(PYTHON_SOURCE_PATHS.iter().copied());
    Command::new("git")
        .args(&args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(", "))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| PYTHON_SOURCE_PATHS.join(", "))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

trait WithChannels {
    fn with_channels(self, channels: usize) -> Self;
}

impl WithChannels for Raster {
    fn with_channels(mut self, channels: usize) -> Self {
        if channels == 1 {
            return self;
        }
        self.channels = channels;
        self
    }
}
