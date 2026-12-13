// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)
// Sources: the public tool descriptions in docs/cleanroom and the Python CLIs.
// The catalogue is what the advisory finder searches. It does not run tools.

use crate::kgenman::{generate, ManMeta, ManOpt};
use crate::kgenwhatis::whatis_entries;

pub const TOOLS: &[&str] = &[
    "kmsquish",
    "ipostscr",
    "mkproto",
    "kgdbm_dump",
    "kautocolor",
    "kcat",
    "kgeneric",
    "kgenwhatis",
    "kgenman",
    "kfindobj",
    "kgrepobj",
    "kdiffobj",
    "kgentbindex",
];

#[derive(Clone, Copy)]
pub struct Flag {
    pub form: &'static str,
    pub arg: Option<&'static str>,
    pub required: bool,
    pub help: &'static str,
}

pub struct ToolInfo {
    pub name: &'static str,
    pub summary: &'static str,
    pub description: &'static str,
    pub flags: &'static [Flag],
}

pub fn tools() -> &'static [ToolInfo] {
    TOOLS_INFO
}

const TOOLS_INFO: &[ToolInfo] = &[
    ToolInfo {
        name: "kmsquish",
        summary: "collapse a multi-column map to one column",
        description: "Collapses a map using a mean (ave), a root-mean-square (rms), or a maximum. Use -abs with the max method to take magnitudes.",
        flags: &[
            Flag { form: "-i", arg: Some("infile"), required: true, help: "input map (.npy or CSV)" },
            Flag { form: "-o", arg: Some("outfile"), required: true, help: "output map (.npy or CSV)" },
            Flag { form: "-method", arg: Some("ave|rms|max"), required: false, help: "ave, rms, or max" },
            Flag { form: "-abs", arg: None, required: false, help: "use magnitudes for the max method" },
        ],
    },
    ToolInfo {
        name: "ipostscr",
        summary: "write a gray or RGB image as EPS or PostScript",
        description: "Writes Encapsulated PostScript (EPSF 3.0) or a PostScript page (DSC 3.0). -ps selects a full page. -w and -h are inches. -h is height, not help; use --help.",
        flags: &[
            Flag { form: "-i", arg: Some("infile"), required: true, help: "input image (.npy, or PNG/PGM)" },
            Flag { form: "-o", arg: Some("outfile"), required: true, help: "output PostScript file" },
            Flag { form: "-w", arg: Some("inches"), required: false, help: "width in inches" },
            Flag { form: "-h", arg: Some("inches"), required: false, help: "height in inches" },
            Flag { form: "-x", arg: Some("inches"), required: false, help: "x offset in inches" },
            Flag { form: "-y", arg: Some("inches"), required: false, help: "y offset in inches" },
            Flag { form: "-ps", arg: None, required: false, help: "plain PostScript page instead of EPS" },
            Flag { form: "-invert", arg: None, required: false, help: "invert sample values" },
        ],
    },
    ToolInfo {
        name: "mkproto",
        summary: "print ANSI C prototypes for function definitions",
        description: "Reads K&R and ANSI C function definitions and prints ANSI prototypes. -s includes static functions.",
        flags: &[
            Flag { form: "-s", arg: None, required: false, help: "include static functions" },
        ],
    },
    ToolInfo {
        name: "kgdbm_dump",
        summary: "list keys and attribute records of a GDBM data file",
        description: "Prints a standard GNU gdbm file using the segment:attribute: key scheme. KRI-modified headers are not documented and are not parsed. VIFF in the 2.x notes is this GDBM container.",
        flags: &[
            Flag { form: "-i", arg: Some("infile"), required: true, help: "GDBM data file" },
            Flag { form: "-little", arg: None, required: false, help: "attribute integers are little-endian" },
            Flag { form: "-bytes", arg: Some("n"), required: false, help: "bytes of each value to show" },
        ],
    },
    ToolInfo {
        name: "kautocolor",
        summary: "colour data with an automatic colour map",
        description: "Builds a grey, rainbow, or distinct colour map and writes an RGB array.",
        flags: &[
            Flag { form: "-i", arg: Some("infile"), required: true, help: "input .npy" },
            Flag { form: "-o", arg: Some("outfile"), required: true, help: "output RGB .npy" },
            Flag { form: "-method", arg: Some("grey|rainbow|distinct"), required: false, help: "grey, rainbow, or distinct" },
            Flag { form: "-levels", arg: Some("n"), required: false, help: "quantisation levels" },
        ],
    },
    ToolInfo {
        name: "kcat",
        summary: "step through a sequence of files",
        description: "Expands glob patterns, orders names with a numeric natural key, and steps forward, in reverse, or bouncing.",
        flags: &[
            Flag { form: "-loops", arg: Some("n"), required: false, help: "number of passes (0 = forever)" },
            Flag { form: "-bounce", arg: None, required: false, help: "go forward then backward" },
            Flag { form: "-reverse", arg: None, required: false, help: "reverse the sequence" },
            Flag { form: "-delay", arg: Some("seconds"), required: false, help: "seconds between steps" },
            Flag { form: "-o", arg: Some("outfile"), required: false, help: "copy each step's file to this path" },
        ],
    },
    ToolInfo {
        name: "kgeneric",
        summary: "run a program from a command template",
        description: "Substitutes {i1} {i2} {o1} {o2} into a command template and runs it without a shell.",
        flags: &[
            Flag { form: "-command", arg: Some("template"), required: true, help: "command template" },
            Flag { form: "-i1", arg: Some("path"), required: false, help: "first input placeholder" },
            Flag { form: "-i2", arg: Some("path"), required: false, help: "second input placeholder" },
            Flag { form: "-o1", arg: Some("path"), required: false, help: "first output placeholder" },
            Flag { form: "-o2", arg: Some("path"), required: false, help: "second output placeholder" },
            Flag { form: "-timeout", arg: Some("seconds"), required: false, help: "kill the command after this many seconds" },
        ],
    },
    ToolInfo {
        name: "kgenwhatis",
        summary: "build a whatis index from man pages",
        description: "Scans directories of section-1 man pages and writes whatis lines.",
        flags: &[
            Flag { form: "-o", arg: Some("outfile"), required: false, help: "output file (default stdout)" },
        ],
    },
    ToolInfo {
        name: "kgenman",
        summary: "generate a section-1 man page from object metadata",
        description: "Reads a TOML object description and writes a roff man page.",
        flags: &[
            Flag { form: "-i", arg: Some("infile"), required: true, help: "TOML metadata file" },
            Flag { form: "-o", arg: Some("outfile"), required: false, help: "output .1 file (default stdout)" },
            Flag { form: "-date", arg: Some("YYYY-MM-DD"), required: false, help: "date for the .TH line" },
        ],
    },
    ToolInfo {
        name: "kfindobj",
        summary: "find software objects in a toolbox tree",
        description: "Locates kroutine, xvroutine, pane, library, and script objects by name glob.",
        flags: &[
            Flag { form: "-tb", arg: Some("toolbox"), required: true, help: "toolbox directory (repeatable)" },
            Flag { form: "-name", arg: Some("glob"), required: false, help: "object name glob" },
            Flag { form: "-type", arg: Some("type"), required: false, help: "object type" },
        ],
    },
    ToolInfo {
        name: "kgrepobj",
        summary: "search the files of software objects",
        description: "Grep inside software objects. -i ignores case. -subdir limits the search to one directory such as src.",
        flags: &[
            Flag { form: "-tb", arg: Some("toolbox"), required: true, help: "toolbox directory (repeatable)" },
            Flag { form: "-name", arg: Some("glob"), required: false, help: "object name glob" },
            Flag { form: "-type", arg: Some("type"), required: false, help: "object type" },
            Flag { form: "-subdir", arg: Some("dir"), required: false, help: "limit to one object subdirectory" },
            Flag { form: "-i", arg: None, required: false, help: "ignore case" },
        ],
    },
    ToolInfo {
        name: "kdiffobj",
        summary: "compare two software object directories",
        description: "Reports files only in A, only in B, and files whose bytes differ. -diff adds a unified diff.",
        flags: &[
            Flag { form: "-diff", arg: None, required: false, help: "print unified diffs of changed files" },
        ],
    },
    ToolInfo {
        name: "kgentbindex",
        summary: "index the software objects in a toolbox",
        description: "Writes type, name, and relative path for each software object.",
        flags: &[
            Flag { form: "-tb", arg: Some("toolbox"), required: true, help: "toolbox directory" },
            Flag { form: "-o", arg: Some("outfile"), required: false, help: "output file (default stdout)" },
        ],
    },
];

pub fn man_page(info: &ToolInfo) -> String {
    let meta = ManMeta {
        name: info.name.into(),
        binary: Some(info.name.into()),
        short_description: info.summary.into(),
        description: Some(info.description.into()),
        toolbox: "visroutine".into(),
        options: info
            .flags
            .iter()
            .map(|f| ManOpt {
                flag: f.form.trim_start_matches('-').to_string(),
                arg: f.arg.map(|s| s.to_string()),
                required: f.required,
                help: f.help.into(),
            })
            .collect(),
        category: None,
        subcategory: None,
        author: None,
        see_also: Vec::new(),
    };
    generate(&meta, Some("2026-12-04"))
}

pub fn whatis_line(info: &ToolInfo) -> String {
    let page = man_page(info);
    whatis_entries(&page, "1")
        .into_iter()
        .next()
        .unwrap_or_default()
}

pub fn suggested_command(info: &ToolInfo) -> String {
    let mut parts = vec!["visroutine".to_string(), info.name.to_string()];
    for f in info.flags {
        if f.required {
            parts.push(f.form.to_string());
            if let Some(arg) = f.arg {
                parts.push(format!("<{arg}>"));
            }
        }
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_has_a_whatis_line() {
        assert_eq!(tools().len(), TOOLS.len());
        for t in tools() {
            let line = whatis_line(t);
            assert!(line.contains(t.name), "{line}");
            assert!(line.contains(" - "), "{line}");
        }
    }
}
