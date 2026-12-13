// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: D7/D8 (migration toolbox lists mkproto), D15 (ISO C function-definition
// grammar, prototype and old-style identifier-list forms).
// Spec: docs/cleanroom/mkproto.md
//
// The scan follows the Python reference. Declarators are parsed with nom.

use std::collections::HashMap;
use std::sync::LazyLock;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, alphanumeric1, space0};
use nom::combinator::{eof, recognize};
use nom::multi::many0;
use nom::sequence::{delimited, pair};
use nom::IResult;
use nom::Parser;
use regex::Regex;

use crate::error::{Error, Result};

const KEYWORDS: &[&str] = &[
    "if", "while", "for", "switch", "return", "sizeof", "do", "else",
];

static WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static STAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\*\s*").unwrap());
static COMMA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*,\s*").unwrap());
static OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(\s+").unwrap());
static CLOSE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+\)").unwrap());
static BRACKETS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[.*?\]").unwrap());
static IDENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_]\w*").unwrap());
static FUNC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Za-z_]\w*)(\s*)\(").unwrap());
static KR_HEAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*[\w\s*]*?\b[A-Za-z_]\w*\s*\(\s*[A-Za-z_]\w*(?:\s*,\s*[A-Za-z_]\w*)*\s*\)")
        .unwrap()
});
static TYPEDEF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(typedef)\b").unwrap());
static STATIC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bstatic\b").unwrap());

pub fn find_prototypes(src: &str, include_static: bool) -> Vec<String> {
    let text = strip_c(src);
    let cs: Vec<char> = text.chars().collect();
    let n = cs.len();
    let mut protos = Vec::new();
    let mut depth = 0i32;
    let mut i = 0usize;
    let mut stmt_start = 0usize;
    while i < n {
        let ch = cs[i];
        if ch == '{' {
            if depth == 0 {
                let mut head: String = cs[stmt_start..i].iter().collect();
                let trimmed = head.trim().to_string();
                let cut = (!trimmed.ends_with(')') && !trimmed.ends_with(';'))
                    || (trimmed.ends_with(')') && head.contains(';'));
                if cut {
                    head = cut_after_semi(head);
                }
                if let Some(proto) = try_definition(&head, include_static) {
                    protos.push(proto);
                }
            }
            depth += 1;
        } else if ch == '}' {
            depth = (depth - 1).max(0);
            if depth == 0 {
                stmt_start = i + 1;
            }
        } else if ch == ';' && depth == 0 {
            let slice: String = cs[stmt_start..i].iter().collect();
            if !KR_HEAD.is_match(&slice) {
                stmt_start = i + 1;
            }
        }
        i += 1;
    }
    protos
}

pub fn prototypes_from_files(
    paths: &[impl AsRef<std::path::Path>],
    include_static: bool,
) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for path in paths {
        let bytes = std::fs::read(path.as_ref())?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        out.extend(find_prototypes(&text, include_static));
    }
    Ok(out)
}

fn cut_after_semi(head: String) -> String {
    match head.rfind(';') {
        Some(p) => head[p + 1..].to_string(),
        None => head,
    }
}

fn strip_c(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let n = b.len();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < n {
        if i + 1 < n && b[i] == '/' && b[i + 1] == '*' {
            let mut j = i + 2;
            while j + 1 < n && !(b[j] == '*' && b[j + 1] == '/') {
                j += 1;
            }
            let end = if j + 1 < n && b[j] == '*' && b[j + 1] == '/' {
                j + 2
            } else {
                n
            };
            let nl = b[i..end].iter().filter(|c| **c == '\n').count();
            out.push(' ');
            out.extend(std::iter::repeat_n('\n', nl));
            i = end;
        } else if i + 1 < n && b[i] == '/' && b[i + 1] == '/' {
            while i < n && b[i] != '\n' {
                i += 1;
            }
        } else if b[i] == '"' || b[i] == '\'' {
            let q = b[i];
            let mut j = i + 1;
            while j < n && b[j] != q {
                if b[j] == '\\' {
                    j += 2;
                } else {
                    j += 1;
                }
            }
            out.push(q);
            out.push(q);
            i = j + 1;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    let text: String = out.into_iter().collect();
    let mut lines = Vec::new();
    let mut cont = false;
    for line in text.split('\n') {
        if cont || line.trim_start().starts_with('#') {
            cont = line.trim_end().ends_with('\\');
            lines.push(String::new());
        } else {
            cont = false;
            lines.push(line.to_string());
        }
    }
    lines.join("\n")
}

fn try_definition(head: &str, include_static: bool) -> Option<String> {
    let mut found = None;
    for caps in FUNC.captures_iter(head) {
        let name = caps.get(1).unwrap().as_str();
        if KEYWORDS.contains(&name) {
            continue;
        }
        let m = caps.get(0).unwrap();
        found = Some((caps.get(1).unwrap().start(), m.end() - 1, name.to_string()));
        break;
    }
    let (name_at, paren, name) = found?;
    let chars: Vec<char> = head.chars().collect();
    let paren = byte_to_char(head, paren);
    let name_at = byte_to_char(head, name_at);
    let mut depth = 0i32;
    let mut j = paren;
    let mut closed = false;
    while j < chars.len() {
        if chars[j] == '(' {
            depth += 1;
        } else if chars[j] == ')' {
            depth -= 1;
            if depth == 0 {
                closed = true;
                break;
            }
        }
        j += 1;
    }
    if !closed {
        return None;
    }
    let rtype_raw: String = chars[..name_at].iter().collect();
    let mut rtype = rtype_raw.trim().to_string();
    let params_raw: String = chars[paren + 1..j].iter().collect();
    let mut params = params_raw.trim().to_string();
    let tail: String = chars[j + 1..].iter().collect();
    let tail = tail.trim().to_string();
    if rtype.contains('=') || rtype.contains('(') || rtype.contains(')') {
        return None;
    }
    if rtype.is_empty() {
        rtype = "int".into();
    }
    if TYPEDEF.is_match(&rtype) {
        return None;
    }
    if STATIC.is_match(&rtype) && !include_static {
        return None;
    }
    if !params.is_empty() && !tail.is_empty() {
        let idents: Vec<String> = params
            .split(',')
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        let mut types: HashMap<String, String> = HashMap::new();
        for decl in tail.split(';') {
            let decl = decl.trim();
            if decl.is_empty() {
                continue;
            }
            let parts = split_top(decl);
            if parts.is_empty() {
                continue;
            }
            let Some((base_raw, first_decl)) = parse_first_decl(&parts[0]) else {
                continue;
            };
            let base = {
                let t = base_raw.trim();
                if t.is_empty() {
                    "int".to_string()
                } else {
                    t.to_string()
                }
            };
            let mut decls = vec![first_decl];
            decls.extend(parts.into_iter().skip(1));
            for d in decls {
                if let Some(nm) = declared_name(&d) {
                    types.insert(nm, format!("{base} {}", d.trim()));
                }
            }
        }
        let plist: Vec<String> = idents
            .iter()
            .map(|id| {
                types
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| format!("int {id}"))
            })
            .collect();
        params = plist.join(", ");
    } else if !tail.is_empty() {
        return None;
    }
    if params.is_empty() {
        params = "void".into();
    }
    Some(format!("{};", norm(&format!("{rtype} {name}({params})"))))
}

fn byte_to_char(s: &str, byte: usize) -> usize {
    s[..byte.min(s.len())].chars().count()
}

fn norm(s: &str) -> String {
    let s = WS.replace_all(s, " ");
    let s = s.trim();
    let s = STAR.replace_all(s, " *");
    let s = s.replace("( *", "(*");
    let s = COMMA.replace_all(&s, ", ");
    let s = OPEN.replace_all(&s, "(");
    CLOSE.replace_all(&s, ")").into_owned()
}

fn split_top(s: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in s.chars() {
        if ch == '(' || ch == '[' {
            depth += 1;
        } else if ch == ')' || ch == ']' {
            depth -= 1;
        }
        if ch == ',' && depth == 0 {
            let t = cur.trim().to_string();
            if !t.is_empty() {
                parts.push(t);
            }
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    let t = cur.trim().to_string();
    if !t.is_empty() {
        parts.push(t);
    }
    parts
}

fn declared_name(decl: &str) -> Option<String> {
    let no_br = BRACKETS.replace_all(decl, "");
    let mut last = None;
    for m in IDENT.find_iter(&no_br) {
        last = Some(m.as_str().to_string());
    }
    last
}

fn ident(input: &str) -> IResult<&str, &str> {
    recognize(pair(
        alt((alpha1, tag("_"))),
        many0(alt((alphanumeric1, tag("_")))),
    ))
    .parse(input)
}

fn stars(input: &str) -> IResult<&str, &str> {
    recognize(many0(tag("*"))).parse(input)
}

fn brackets(input: &str) -> IResult<&str, &str> {
    recognize(many0(delimited(
        tag("["),
        nom::bytes::complete::take_while(|c: char| c != ']'),
        tag("]"),
    )))
    .parse(input)
}

fn decl_tail(input: &str) -> IResult<&str, (&str, &str, &str)> {
    let (input, _) = space0(input)?;
    let (input, st) = stars(input)?;
    let (input, _) = space0(input)?;
    let (input, name) = ident(input)?;
    let (input, _) = space0(input)?;
    let (input, br) = brackets(input)?;
    let (input, _) = space0(input)?;
    let (input, _) = eof(input)?;
    Ok((input, (st, name, br)))
}

/// Shortest-base declarator split, matching the non-greedy Python regex.
fn parse_first_decl(s: &str) -> Option<(String, String)> {
    let s = s.trim();
    let mut i = 0usize;
    while i <= s.len() {
        if s.is_char_boundary(i) {
            if let Ok((rest, (st, name, br))) = decl_tail(&s[i..]) {
                if rest.is_empty() && !name.is_empty() {
                    return Some((s[..i].trim().to_string(), format!("{st}{name}{br}")));
                }
            }
        }
        i += 1;
    }
    None
}

pub fn read_prototypes(path: &std::path::Path, include_static: bool) -> Result<Vec<String>> {
    prototypes_from_files(&[path], include_static).map_err(|e| Error::new(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = concat!(
        "#include <x.h>\n/* int fake(int) { */\nstatic int helper(int a) { return a; }\n",
        "char *dup_str(const char *s, size_t n)\n{ char *t = \"{\"; return 0; }\n",
        "int old(a, p, q)\nint a;\nchar *p, q[10];\n{ if (a) { return 1; } return 0; }\n",
        "void noargs() { }\nstruct pt { int x; };\nint table[3] = {1, 2, 3};\n",
        "extern int g(size_t);\nunsigned long count(unsigned int x, struct pt *v) { return x; }\n",
    );

    #[test]
    fn ansi_kr_and_static() {
        assert_eq!(
            find_prototypes(SRC, false),
            vec![
                "char *dup_str(const char *s, size_t n);",
                "int old(int a, char *p, char q[10]);",
                "void noargs(void);",
                "unsigned long count(unsigned int x, struct pt *v);",
            ]
        );
        assert!(find_prototypes(SRC, true).contains(&"static int helper(int a);".to_string()));
    }

    #[test]
    fn pointers_and_kr_stars() {
        let extra = "\nint fp(void (*cb)(int, char *), int n) { return n; }\n\
                     int knr(a, b)\nint a, *b;\n{ return a; }\n\
                     static void hidden(void) { }\n\
                     int main(int argc, char **argv) { return 0; }\n";
        assert_eq!(
            find_prototypes(extra, true),
            vec![
                "int fp(void (*cb)(int, char *), int n);",
                "int knr(int a, int *b);",
                "static void hidden(void);",
                "int main(int argc, char * *argv);",
            ]
        );
    }
}
