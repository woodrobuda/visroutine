// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: the Python argparse CLIs in src/visroutine. Flag names match.

use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::{value_parser, Arg, ArgAction, Command};
use visroutine::catalog::TOOLS;
use visroutine::ipostscr::PsOptions;
use visroutine::kgenman::ManMeta;

pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    fn out(code: i32, stdout: impl Into<String>) -> Self {
        Self {
            code,
            stdout: stdout.into(),
            stderr: String::new(),
        }
    }
    fn err(code: i32, stderr: impl Into<String>) -> Self {
        Self {
            code,
            stdout: String::new(),
            stderr: stderr.into(),
        }
    }
}

const LONGS: &[&str] = &[
    "method", "abs", "ps", "invert", "little", "bytes", "levels", "loops", "bounce", "reverse",
    "delay", "command", "i1", "i2", "o1", "o2", "timeout", "date", "name", "type", "subdir", "tb",
    "diff",
];

pub fn invoke(argv0: &str, args: &[String]) -> Outcome {
    let mut args = args.to_vec();
    if let Some(base) = std::path::Path::new(argv0)
        .file_name()
        .and_then(|s| s.to_str())
    {
        if let Some(rest) = base.strip_prefix("vr-") {
            args.insert(0, rest.replace('-', "_"));
        }
    }
    if args.first().map(String::as_str) == Some("ai") {
        return ai_dispatch(&args[1..]);
    }
    if args.is_empty()
        || args[0] == "-h"
        || args[0] == "--help"
        || !TOOLS.contains(&args[0].as_str())
    {
        let msg = format!(
            "usage: visroutine <tool> [args]\ntools: {}\n",
            TOOLS.join(", ")
        );
        let code = if !args.is_empty() && (args[0] == "-h" || args[0] == "--help") {
            0
        } else {
            2
        };
        return Outcome::out(code, msg);
    }
    let tool = args[0].clone();
    let rest = rewrite(&args[1..]);
    match tool.as_str() {
        "kmsquish" => kmsquish(&rest),
        "ipostscr" => ipostscr(&rest),
        "mkproto" => mkproto(&rest),
        "kgdbm_dump" => kgdbm(&rest),
        "kautocolor" => kautocolor(&rest),
        "kcat" => kcat(&rest),
        "kgeneric" => kgeneric(&rest),
        "kgenwhatis" => kgenwhatis(&rest),
        "kgenman" => kgenman(&rest),
        "kfindobj" => kfindobj(&rest),
        "kgrepobj" => kgrepobj(&rest),
        "kdiffobj" => kdiffobj(&rest),
        "kgentbindex" => kgentbindex(&rest),
        _ => Outcome::err(2, "unknown tool\n"),
    }
}

fn rewrite(args: &[String]) -> Vec<String> {
    args.iter()
        .map(|a| {
            if let Some(body) = a.strip_prefix('-') {
                if let Some(name) = body.strip_prefix('-') {
                    let _ = name;
                    return a.clone();
                }
                let name = body.split('=').next().unwrap_or(body);
                if LONGS.contains(&name) {
                    return format!("-{a}");
                }
            }
            a.clone()
        })
        .collect()
}

fn base(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .disable_help_flag(true)
        .color(clap::ColorChoice::Never)
        .arg(Arg::new("help").long("help").action(ArgAction::Help))
}

fn with_short_help(name: &'static str, about: &'static str) -> Command {
    base(name, about).arg(Arg::new("short_help").short('h').action(ArgAction::Help))
}

fn matches(cmd: Command, args: &[String]) -> Result<clap::ArgMatches, Outcome> {
    let mut full = vec![cmd.get_name().to_string()];
    full.extend(args.iter().cloned());
    match cmd.try_get_matches_from(full) {
        Ok(m) => Ok(m),
        Err(e) => {
            let help = e.kind() == clap::error::ErrorKind::DisplayHelp
                || e.kind() == clap::error::ErrorKind::DisplayVersion;
            let text = format!("{e}");
            let text = if text.ends_with('\n') {
                text
            } else {
                format!("{text}\n")
            };
            if help {
                Err(Outcome::out(0, text))
            } else {
                Err(Outcome::err(2, text))
            }
        }
    }
}

fn fail(err: visroutine::Error) -> Outcome {
    Outcome::err(1, format!("{err}\n"))
}

fn kmsquish(args: &[String]) -> Outcome {
    let cmd = with_short_help("kmsquish", "Collapse a map to one column.")
        .arg(Arg::new("input").short('i').required(true))
        .arg(Arg::new("output").short('o').required(true))
        .arg(
            Arg::new("method")
                .long("method")
                .default_value("ave")
                .value_parser(["ave", "rms", "max"]),
        )
        .arg(Arg::new("abs").long("abs").action(ArgAction::SetTrue));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let input = PathBuf::from(m.get_one::<String>("input").unwrap());
    let output = PathBuf::from(m.get_one::<String>("output").unwrap());
    let method = m.get_one::<String>("method").unwrap();
    let map = match visroutine::array::load_map_file(&input) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let out = match visroutine::kmsquish::squish(&map, method, m.get_flag("abs")) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    match visroutine::array::save_map_file(&output, &out) {
        Ok(()) => Outcome::out(0, ""),
        Err(e) => fail(e),
    }
}

fn ipostscr(args: &[String]) -> Outcome {
    let cmd = base("ipostscr", "Image to PostScript.")
        .arg(Arg::new("input").short('i').required(true))
        .arg(Arg::new("output").short('o').required(true))
        .arg(
            Arg::new("width")
                .short('w')
                .value_parser(value_parser!(f64)),
        )
        .arg(
            Arg::new("height")
                .short('h')
                .value_parser(value_parser!(f64)),
        )
        .arg(
            Arg::new("xoff")
                .short('x')
                .value_parser(value_parser!(f64))
                .default_value("0"),
        )
        .arg(
            Arg::new("yoff")
                .short('y')
                .value_parser(value_parser!(f64))
                .default_value("0"),
        )
        .arg(Arg::new("ps").long("ps").action(ArgAction::SetTrue))
        .arg(Arg::new("invert").long("invert").action(ArgAction::SetTrue));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let input = PathBuf::from(m.get_one::<String>("input").unwrap());
    let output = PathBuf::from(m.get_one::<String>("output").unwrap());
    let image = match visroutine::ipostscr::load_path(&input) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let opt = PsOptions {
        width_in: m.get_one::<f64>("width").copied(),
        height_in: m.get_one::<f64>("height").copied(),
        x_off_in: m.get_one::<f64>("xoff").copied().unwrap_or(0.0),
        y_off_in: m.get_one::<f64>("yoff").copied().unwrap_or(0.0),
        eps: !m.get_flag("ps"),
        invert: m.get_flag("invert"),
        title: "ipostscr output".into(),
    };
    let (_bbox, text) = match visroutine::ipostscr::write_postscript(&image, &opt) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    match std::fs::write(&output, text) {
        Ok(()) => Outcome::out(0, ""),
        Err(e) => Outcome::err(1, format!("{e}\n")),
    }
}

fn mkproto(args: &[String]) -> Outcome {
    let cmd = with_short_help(
        "mkproto",
        "Print ANSI prototypes for C function definitions.",
    )
    .arg(
        Arg::new("files")
            .required(true)
            .num_args(1..)
            .action(ArgAction::Append),
    )
    .arg(Arg::new("static").short('s').action(ArgAction::SetTrue));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let files: Vec<String> = m.get_many::<String>("files").unwrap().cloned().collect();
    match visroutine::mkproto::prototypes_from_files(&files, m.get_flag("static")) {
        Ok(lines) => {
            if lines.is_empty() {
                Outcome::out(0, "")
            } else {
                Outcome::out(0, format!("{}\n", lines.join("\n")))
            }
        }
        Err(e) => fail(e),
    }
}

fn kgdbm(args: &[String]) -> Outcome {
    let cmd = with_short_help("kgdbm_dump", "Print the entries of a GDBM data file.")
        .arg(Arg::new("input").short('i').required(true))
        .arg(Arg::new("little").long("little").action(ArgAction::SetTrue))
        .arg(
            Arg::new("bytes")
                .long("bytes")
                .value_parser(value_parser!(usize))
                .default_value("32"),
        );
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let input = PathBuf::from(m.get_one::<String>("input").unwrap());
    let db = match visroutine::kgdbm::open_standard(&input) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let text = visroutine::kgdbm::format_dump(
        &visroutine::kgdbm::entries(&db),
        m.get_flag("little"),
        *m.get_one::<usize>("bytes").unwrap_or(&32),
    );
    Outcome::out(0, text)
}

fn kautocolor(args: &[String]) -> Outcome {
    let cmd = with_short_help("kautocolor", "Colour data with an automatic colour map.")
        .arg(Arg::new("input").short('i').required(true))
        .arg(Arg::new("output").short('o').required(true))
        .arg(
            Arg::new("method")
                .long("method")
                .default_value("rainbow")
                .value_parser(["grey", "rainbow", "distinct"]),
        )
        .arg(
            Arg::new("levels")
                .long("levels")
                .value_parser(value_parser!(usize))
                .default_value("256"),
        );
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let input = PathBuf::from(m.get_one::<String>("input").unwrap());
    let output = PathBuf::from(m.get_one::<String>("output").unwrap());
    let arr = match visroutine::array::load_npy(&match std::fs::read(&input) {
        Ok(b) => b,
        Err(e) => return Outcome::err(1, format!("{e}\n")),
    }) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let colored = match visroutine::kautocolor::autocolor(
        &arr,
        m.get_one::<String>("method").unwrap(),
        *m.get_one::<usize>("levels").unwrap(),
    ) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let rgb = visroutine::kautocolor::apply_shaped(&colored);
    match visroutine::array::save_npy(&rgb)
        .and_then(|b| std::fs::write(&output, b).map_err(visroutine::Error::from))
    {
        Ok(()) => Outcome::out(0, ""),
        Err(e) => fail(e),
    }
}

fn kcat(args: &[String]) -> Outcome {
    let cmd = with_short_help("kcat", "Step through files in sequence.")
        .arg(
            Arg::new("files")
                .required(true)
                .num_args(1..)
                .action(ArgAction::Append),
        )
        .arg(
            Arg::new("loops")
                .long("loops")
                .value_parser(value_parser!(i32))
                .default_value("1"),
        )
        .arg(Arg::new("bounce").long("bounce").action(ArgAction::SetTrue))
        .arg(
            Arg::new("reverse")
                .long("reverse")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("delay")
                .long("delay")
                .value_parser(value_parser!(f64))
                .default_value("0"),
        )
        .arg(Arg::new("output").short('o'));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let files: Vec<String> = m.get_many::<String>("files").unwrap().cloned().collect();
    let seq = visroutine::kcat::sequence(&files, m.get_flag("reverse"));
    let loops = *m.get_one::<i32>("loops").unwrap_or(&1);
    let bounce = m.get_flag("bounce");
    let delay = *m.get_one::<f64>("delay").unwrap_or(&0.0);
    let out_path = m.get_one::<String>("output").map(PathBuf::from);
    let one = visroutine::kcat::steps(&seq, 1, bounce);
    if one.is_empty() {
        return Outcome::out(0, "");
    }
    let passes: Vec<Vec<String>> = if loops <= 0 {
        Vec::new()
    } else {
        vec![visroutine::kcat::steps(&seq, loops, bounce)]
    };
    let mut stdout = String::new();
    let mut emit = |batch: &[String]| -> Result<(), Outcome> {
        for f in batch {
            if let Some(dest) = &out_path {
                std::fs::copy(f, dest).map_err(|e| Outcome::err(1, format!("{e}\n")))?;
            }
            stdout.push_str(f);
            stdout.push('\n');
            if delay > 0.0 {
                std::thread::sleep(std::time::Duration::from_secs_f64(delay));
            }
        }
        Ok(())
    };
    if loops <= 0 {
        loop {
            if let Err(e) = emit(&one) {
                return e;
            }
        }
    } else if let Err(e) = emit(&passes[0]) {
        return e;
    }
    Outcome::out(0, stdout)
}

fn kgeneric(args: &[String]) -> Outcome {
    let cmd = with_short_help("kgeneric", "Run a program from a command template.")
        .arg(Arg::new("command").long("command").required(true))
        .arg(Arg::new("i1").long("i1"))
        .arg(Arg::new("i2").long("i2"))
        .arg(Arg::new("o1").long("o1"))
        .arg(Arg::new("o2").long("o2"))
        .arg(
            Arg::new("timeout")
                .long("timeout")
                .value_parser(value_parser!(f64)),
        );
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let mut vals = BTreeMap::new();
    for key in ["i1", "i2", "o1", "o2"] {
        if let Some(v) = m.get_one::<String>(key) {
            vals.insert(key.to_string(), v.clone());
        }
    }
    let template = m.get_one::<String>("command").unwrap();
    match visroutine::kgeneric::run(template, &vals, m.get_one::<f64>("timeout").copied()) {
        Ok(code) => Outcome::out(code, ""),
        Err(e) => fail(e),
    }
}

fn kgenman(args: &[String]) -> Outcome {
    let cmd = with_short_help(
        "kgenman",
        "Generate a man page from object metadata (TOML).",
    )
    .arg(Arg::new("input").short('i').required(true))
    .arg(Arg::new("output").short('o'))
    .arg(Arg::new("date").long("date"));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let text = match std::fs::read_to_string(m.get_one::<String>("input").unwrap()) {
        Ok(t) => t,
        Err(e) => return Outcome::err(1, format!("{e}\n")),
    };
    let meta = match ManMeta::from_toml(&text) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let page =
        visroutine::kgenman::generate(&meta, m.get_one::<String>("date").map(String::as_str));
    if let Some(path) = m.get_one::<String>("output") {
        match std::fs::write(path, &page) {
            Ok(()) => Outcome::out(0, ""),
            Err(e) => Outcome::err(1, format!("{e}\n")),
        }
    } else {
        Outcome::out(0, page)
    }
}

fn kgenwhatis(args: &[String]) -> Outcome {
    let cmd = with_short_help("kgenwhatis", "Build a whatis file from man pages.")
        .arg(
            Arg::new("dirs")
                .required(true)
                .num_args(1..)
                .action(ArgAction::Append),
        )
        .arg(Arg::new("output").short('o'));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let dirs: Vec<String> = m.get_many::<String>("dirs").unwrap().cloned().collect();
    let lines = visroutine::kgenwhatis::scan(&dirs);
    let text = if lines.is_empty() {
        "\n".to_string()
    } else {
        format!("{}\n", lines.join("\n"))
    };
    if let Some(path) = m.get_one::<String>("output") {
        match std::fs::write(path, &text) {
            Ok(()) => Outcome::out(0, ""),
            Err(e) => Outcome::err(1, format!("{e}\n")),
        }
    } else {
        Outcome::out(0, text)
    }
}

fn kfindobj(args: &[String]) -> Outcome {
    let cmd = with_short_help("kfindobj", "Find software objects in toolboxes.")
        .arg(
            Arg::new("tb")
                .long("tb")
                .action(ArgAction::Append)
                .required(true),
        )
        .arg(Arg::new("name").long("name").default_value("*"))
        .arg(Arg::new("type").long("type").value_parser([
            "kroutine",
            "xvroutine",
            "pane",
            "library",
            "script",
        ]));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let tbs: Vec<PathBuf> = m
        .get_many::<String>("tb")
        .unwrap()
        .map(PathBuf::from)
        .collect();
    let hits = visroutine::toolbox::find_objects(
        &tbs,
        m.get_one::<String>("name").unwrap(),
        m.get_one::<String>("type").map(String::as_str),
    );
    let text = visroutine::toolbox::format_find(&hits);
    Outcome::out(if hits.is_empty() { 1 } else { 0 }, text)
}

fn kgrepobj(args: &[String]) -> Outcome {
    let cmd = with_short_help("kgrepobj", "Grep inside software objects.")
        .arg(Arg::new("pattern").required(true))
        .arg(
            Arg::new("tb")
                .long("tb")
                .action(ArgAction::Append)
                .required(true),
        )
        .arg(Arg::new("name").long("name").default_value("*"))
        .arg(Arg::new("type").long("type").value_parser([
            "kroutine",
            "xvroutine",
            "pane",
            "library",
            "script",
        ]))
        .arg(Arg::new("subdir").long("subdir"))
        .arg(Arg::new("ignore").short('i').action(ArgAction::SetTrue));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let tbs: Vec<PathBuf> = m
        .get_many::<String>("tb")
        .unwrap()
        .map(PathBuf::from)
        .collect();
    let objs = visroutine::toolbox::find_objects(
        &tbs,
        m.get_one::<String>("name").unwrap(),
        m.get_one::<String>("type").map(String::as_str),
    );
    let hits = match visroutine::toolbox::grep(
        &objs,
        m.get_one::<String>("pattern").unwrap(),
        m.get_flag("ignore"),
        m.get_one::<String>("subdir").map(String::as_str),
    ) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let mut stdout = String::new();
    for h in &hits {
        stdout.push_str(&format!(
            "{}/{}/{}:{}:{}\n",
            h.toolbox, h.name, h.rel, h.line, h.text
        ));
    }
    Outcome::out(if hits.is_empty() { 1 } else { 0 }, stdout)
}

fn kdiffobj(args: &[String]) -> Outcome {
    let cmd = with_short_help("kdiffobj", "Compare two software objects.")
        .arg(Arg::new("obj_a").required(true))
        .arg(Arg::new("obj_b").required(true))
        .arg(Arg::new("diff").long("diff").action(ArgAction::SetTrue));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let a = PathBuf::from(m.get_one::<String>("obj_a").unwrap());
    let b = PathBuf::from(m.get_one::<String>("obj_b").unwrap());
    let diff = visroutine::toolbox::compare(&a, &b);
    let mut stdout = String::new();
    for f in &diff.only_a {
        stdout.push_str(&format!("only in A: {f}\n"));
    }
    for f in &diff.only_b {
        stdout.push_str(&format!("only in B: {f}\n"));
    }
    for f in &diff.changed {
        stdout.push_str(&format!("differs: {f}\n"));
        if m.get_flag("diff") {
            stdout.push_str(&visroutine::toolbox::unified(&a, &b, f));
        }
    }
    let code = if diff.only_a.is_empty() && diff.only_b.is_empty() && diff.changed.is_empty() {
        0
    } else {
        1
    };
    Outcome::out(code, stdout)
}

fn kgentbindex(args: &[String]) -> Outcome {
    let cmd = with_short_help("kgentbindex", "Index the objects in a toolbox.")
        .arg(Arg::new("tb").long("tb").required(true))
        .arg(Arg::new("output").short('o'));
    let m = match matches(cmd, args) {
        Ok(m) => m,
        Err(o) => return o,
    };
    let tb = PathBuf::from(m.get_one::<String>("tb").unwrap());
    let text = format!("{}\n", visroutine::toolbox::index_lines(&tb).join("\n"));
    if let Some(path) = m.get_one::<String>("output") {
        match std::fs::write(path, &text) {
            Ok(()) => Outcome::out(0, ""),
            Err(e) => Outcome::err(1, format!("{e}\n")),
        }
    } else {
        Outcome::out(0, text)
    }
}

fn ai_dispatch(args: &[String]) -> Outcome {
    #[cfg(not(feature = "ai"))]
    {
        let _ = args;
        Outcome::err(
            2,
            "AI is disabled in this build (cargo feature `ai` is off). Nothing is listening.\n",
        )
    }
    #[cfg(feature = "ai")]
    {
        ai_on(args)
    }
}

#[cfg(feature = "ai")]
fn ai_on(args: &[String]) -> Outcome {
    let cfg = match visroutine_ai::load_config() {
        Ok(c) => c,
        Err(e) => return Outcome::err(2, format!("{e}\n")),
    };
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    if !cfg.enabled && cmd != "status" {
        return Outcome::err(
            2,
            "AI is disabled (VISROUTINE_AI is off and no config enables it). Nothing is listening.\n",
        );
    }
    fn show<E: std::fmt::Display>(result: Result<String, E>) -> Outcome {
        match result {
            Ok(body) => Outcome::out(0, format!("{body}\n")),
            Err(e) => Outcome::err(2, format!("{e}\n")),
        }
    }
    match cmd {
        "status" => Outcome::out(
            0,
            format!(
                "{{\"enabled\":{},\"listening\":false}}\n",
                if cfg.enabled { "true" } else { "false" }
            ),
        ),
        "serve" => match visroutine_ai::serve(&cfg) {
            Ok(()) => Outcome::out(0, ""),
            Err(e) => Outcome::err(2, format!("{e}\nNothing is listening.\n")),
        },
        "find" => show(visroutine_ai::find_live(&cfg, &args[1..].join(" "))),
        "explain" => {
            let kind = args.get(1).map(String::as_str).unwrap_or("mkproto");
            let text = if let Some(path) = args.get(2) {
                match std::fs::read_to_string(path) {
                    Ok(t) => t,
                    Err(e) => return Outcome::err(1, format!("{e}\n")),
                }
            } else {
                String::new()
            };
            show(visroutine_ai::explain_live(&cfg, kind, &text))
        }
        "identify" => {
            let Some(path) = args.get(1) else {
                return Outcome::err(2, "usage: visroutine ai identify <path>\n");
            };
            show(visroutine_ai::identify_live(
                &cfg,
                std::path::Path::new(path),
            ))
        }
        _ => Outcome::err(
            2,
            "usage: visroutine ai status|find|explain|identify|serve\n",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_and_help() {
        let u = invoke("visroutine", &[]);
        assert_eq!(u.code, 2);
        assert!(u.stdout.contains("usage: visroutine <tool> [args]"));
        assert!(u.stdout.contains("kmsquish"));
        let h = invoke("visroutine", &["--help".into()]);
        assert_eq!(h.code, 0);
        assert!(h.stdout.contains("mkproto"));
        let d = invoke("visroutine", &["nope".into()]);
        assert_eq!(d.code, 2);
    }

    #[test]
    fn ai_build_does_not_listen() {
        let o = invoke("visroutine", &["ai".into(), "serve".into()]);
        assert_ne!(o.code, 0);
        let blob = format!("{}{}", o.stdout, o.stderr);
        assert!(
            blob.contains("Nothing is listening") || blob.contains("disabled"),
            "{blob}"
        );
    }

    #[test]
    fn vr_prefix_and_kmsquish_flags() {
        let o = invoke("vr-kmsquish", &["--help".into()]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(
            o.stdout.contains("-method") || o.stdout.contains("--method"),
            "{}",
            o.stdout
        );
        let h = invoke("visroutine", &["ipostscr".into(), "--help".into()]);
        assert_eq!(h.code, 0, "{}", h.stderr);
        assert!(h.stdout.contains("-h"), "{}", h.stdout);
    }
}
