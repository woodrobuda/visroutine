// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: Python difflib.SequenceMatcher / unified_diff, used by kdiffobj.
// The matcher follows CPython's junk-free longest-match (autojunk at 200 lines).

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tag {
    Replace,
    Delete,
    Insert,
    Equal,
}

#[derive(Clone, Debug)]
struct Op {
    tag: Tag,
    i1: usize,
    i2: usize,
    j1: usize,
    j2: usize,
}

struct Matcher<'a> {
    a: &'a [String],
    b: &'a [String],
    b2j: HashMap<&'a str, Vec<usize>>,
    bjunk: HashSet<&'a str>,
}

impl<'a> Matcher<'a> {
    fn new(a: &'a [String], b: &'a [String]) -> Self {
        let mut b2j: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, elt) in b.iter().enumerate() {
            b2j.entry(elt.as_str()).or_default().push(i);
        }
        let bjunk = HashSet::new();
        let n = b.len();
        if n >= 200 {
            let ntest = n / 100 + 1;
            let popular: Vec<&str> = b2j
                .iter()
                .filter(|(_, idxs)| idxs.len() > ntest)
                .map(|(k, _)| *k)
                .collect();
            for elt in popular {
                b2j.remove(elt);
            }
        }
        Self { a, b, b2j, bjunk }
    }

    fn find_longest_match(
        &self,
        alo: usize,
        ahi: usize,
        blo: usize,
        bhi: usize,
    ) -> (usize, usize, usize) {
        let mut besti = alo;
        let mut bestj = blo;
        let mut bestsize = 0usize;
        let mut j2len: HashMap<usize, usize> = HashMap::new();
        for i in alo..ahi {
            let mut newj2len = HashMap::new();
            if let Some(js) = self.b2j.get(self.a[i].as_str()) {
                for &j in js {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j2len.get(&j.wrapping_sub(1)).copied().unwrap_or(0) + 1;
                    newj2len.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = newj2len;
        }
        while besti > alo
            && bestj > blo
            && !self.bjunk.contains(self.b[bestj - 1].as_str())
            && self.a[besti - 1] == self.b[bestj - 1]
        {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && !self.bjunk.contains(self.b[bestj + bestsize].as_str())
            && self.a[besti + bestsize] == self.b[bestj + bestsize]
        {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }

    fn matching_blocks(&self) -> Vec<(usize, usize, usize)> {
        let la = self.a.len();
        let lb = self.b.len();
        let mut queue = vec![(0usize, la, 0usize, lb)];
        let mut blocks = Vec::new();
        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let (i, j, k) = self.find_longest_match(alo, ahi, blo, bhi);
            if k > 0 {
                blocks.push((i, j, k));
                if alo < i && blo < j {
                    queue.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    queue.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        blocks.sort();
        let mut i1 = 0usize;
        let mut j1 = 0usize;
        let mut k1 = 0usize;
        let mut non_adj = Vec::new();
        for (i2, j2, k2) in blocks {
            if i1 + k1 == i2 && j1 + k1 == j2 {
                k1 += k2;
            } else {
                if k1 > 0 {
                    non_adj.push((i1, j1, k1));
                }
                i1 = i2;
                j1 = j2;
                k1 = k2;
            }
        }
        if k1 > 0 {
            non_adj.push((i1, j1, k1));
        }
        non_adj.push((la, lb, 0));
        non_adj
    }

    fn opcodes(&self) -> Vec<Op> {
        let mut i = 0usize;
        let mut j = 0usize;
        let mut answer = Vec::new();
        for (ai, bj, size) in self.matching_blocks() {
            let tag = if i < ai && j < bj {
                Some(Tag::Replace)
            } else if i < ai {
                Some(Tag::Delete)
            } else if j < bj {
                Some(Tag::Insert)
            } else {
                None
            };
            if let Some(tag) = tag {
                answer.push(Op {
                    tag,
                    i1: i,
                    i2: ai,
                    j1: j,
                    j2: bj,
                });
            }
            i = ai + size;
            j = bj + size;
            if size > 0 {
                answer.push(Op {
                    tag: Tag::Equal,
                    i1: ai,
                    i2: i,
                    j1: bj,
                    j2: j,
                });
            }
        }
        answer
    }
}

fn grouped(a: &[String], b: &[String], n: usize) -> Vec<Vec<Op>> {
    let m = Matcher::new(a, b);
    let mut codes = m.opcodes();
    if codes.is_empty() {
        codes.push(Op {
            tag: Tag::Equal,
            i1: 0,
            i2: 1,
            j1: 0,
            j2: 1,
        });
    }
    if codes[0].tag == Tag::Equal {
        let c = &mut codes[0];
        c.i1 = c.i1.max(c.i2.saturating_sub(n));
        c.j1 = c.j1.max(c.j2.saturating_sub(n));
    }
    if codes.last().unwrap().tag == Tag::Equal {
        let c = codes.last_mut().unwrap();
        c.i2 = c.i2.min(c.i1 + n);
        c.j2 = c.j2.min(c.j1 + n);
    }
    let nn = n + n;
    let mut group = Vec::new();
    let mut groups = Vec::new();
    for code in codes {
        let mut i1 = code.i1;
        let mut j1 = code.j1;
        if code.tag == Tag::Equal && code.i2 - code.i1 > nn {
            group.push(Op {
                tag: Tag::Equal,
                i1,
                i2: code.i2.min(i1 + n),
                j1,
                j2: code.j2.min(j1 + n),
            });
            groups.push(std::mem::take(&mut group));
            i1 = code.i1.max(code.i2.saturating_sub(n));
            j1 = code.j1.max(code.j2.saturating_sub(n));
        }
        group.push(Op {
            tag: code.tag,
            i1,
            i2: code.i2,
            j1,
            j2: code.j2,
        });
    }
    if !(group.len() == 1 && group[0].tag == Tag::Equal) && !group.is_empty() {
        groups.push(group);
    }
    groups
}

fn format_range(start: usize, stop: usize) -> String {
    let mut beginning = start + 1;
    let length = stop - start;
    if length == 1 {
        return beginning.to_string();
    }
    if length == 0 {
        beginning -= 1;
    }
    format!("{beginning},{length}")
}

pub fn unified_diff(a: &[String], b: &[String], from: &str, to: &str) -> String {
    let groups = grouped(a, b, 3);
    if groups.is_empty() {
        return String::new();
    }
    let mut out = format!("--- {from}\n+++ {to}\n");
    for group in groups {
        let first = &group[0];
        let last = group.last().unwrap();
        out.push_str(&format!(
            "@@ -{} +{} @@\n",
            format_range(first.i1, last.i2),
            format_range(first.j1, last.j2)
        ));
        for op in &group {
            match op.tag {
                Tag::Equal => {
                    for line in &a[op.i1..op.i2] {
                        out.push(' ');
                        out.push_str(line);
                    }
                }
                Tag::Delete => {
                    for line in &a[op.i1..op.i2] {
                        out.push('-');
                        out.push_str(line);
                    }
                }
                Tag::Insert => {
                    for line in &b[op.j1..op.j2] {
                        out.push('+');
                        out.push_str(line);
                    }
                }
                Tag::Replace => {
                    for line in &a[op.i1..op.i2] {
                        out.push('-');
                        out.push_str(line);
                    }
                    for line in &b[op.j1..op.j2] {
                        out.push('+');
                        out.push_str(line);
                    }
                }
            }
        }
    }
    out
}

pub fn read_lines(path: &std::path::Path) -> Vec<String> {
    let data = std::fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&data);
    split_keep(&text)
}

fn split_keep(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (i, c) in text.char_indices() {
        if c == '\n' {
            lines.push(text[start..=i].to_string());
            start = i + c.len_utf8();
        }
    }
    if start < text.len() {
        lines.push(text[start..].to_string());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_line_and_hunk() {
        let a = vec!["one\n".to_string()];
        let b = vec!["two\n".to_string()];
        assert_eq!(
            unified_diff(&a, &b, "a/src/x.c", "b/src/x.c"),
            "--- a/src/x.c\n+++ b/src/x.c\n@@ -1 +1 @@\n-one\n+two\n"
        );
        let a = ["a\n", "b\n", "c\n", "d\n"].map(str::to_string).to_vec();
        let b = ["a\n", "x\n", "c\n", "d\n", "e\n"]
            .map(str::to_string)
            .to_vec();
        assert_eq!(
            unified_diff(&a, &b, "a/f", "b/f"),
            "--- a/f\n+++ b/f\n@@ -1,4 +1,5 @@\n a\n-b\n+x\n c\n d\n+e\n"
        );
    }
}
