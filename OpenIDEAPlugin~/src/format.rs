//! Reformat Code for ShaderLab and HLSL.
//!
//! Keeps the line structure (no line is joined or split, braces stay where they
//! are) and only rewrites whitespace:
//! - indentation from `{ }`, `( )` / `[ ]` and Unity's block macros
//!   (`CBUFFER_START` ... `CBUFFER_END`); `HLSLPROGRAM` / `CGPROGRAM` contents stay
//!   at the level of the keyword, as in Unity's own shaders. `#pragma`,
//!   `#include` and `#define` follow the code; `#if` / `#else` / `#endif` keep
//!   the indentation they were written with, and the code between them is not
//!   indented further (each branch starts from the level at `#if`);
//! - no space before a comma and one after it; one space around `=` at the
//!   ShaderLab level (`"Queue" = "Geometry"`, `= (1, 1, 1, 1)`);
//! - no trailing whitespace, at most two blank lines in a row, none at the start
//!   or the end, and one newline at the end.
//!
//! Lines continuing a `\` macro are left alone; the inner lines of a multi-line
//! comment move by as much as the line the comment starts on.

use crate::analysis::Doc;
use crate::data;
use crate::lexer::{Kind, Lexeme, directive_name};
use std::ops::Range;

const MAX_BLANK_LINES: usize = 2;

/// Block macros that indent their contents like braces.
fn opens(word: &str) -> bool {
    data::HLSL_BLOCKS.iter().any(|p| p.open == word)
}

fn closes(word: &str) -> bool {
    data::HLSL_BLOCKS.iter().any(|p| p.close == word)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub tab_size: usize,
    pub insert_spaces: bool,
}

impl Options {
    fn indent(&self, level: usize) -> String {
        if self.insert_spaces { " ".repeat(level * self.tab_size) } else { "\t".repeat(level) }
    }

    /// Width of leading whitespace in columns.
    fn columns(&self, ws: &str) -> usize {
        ws.chars().fold(0, |c, ch| if ch == '\t' { (c / self.tab_size + 1) * self.tab_size } else { c + 1 })
    }

    fn whitespace(&self, columns: usize) -> String {
        if self.insert_spaces {
            " ".repeat(columns)
        } else {
            format!("{}{}", "\t".repeat(columns / self.tab_size), " ".repeat(columns % self.tab_size))
        }
    }
}

/// A replacement of `range` (byte offsets) by `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub range: Range<usize>,
    pub text: String,
}

struct Line {
    /// Start of the line and end of its content (before `\r\n` / `\n`).
    start: usize,
    end: usize,
    /// Start of the next line (`text.len()` for the last).
    next: usize,
}

fn lines(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut start = 0;
    loop {
        let nl = text[start..].find('\n').map(|i| start + i);
        let raw_end = nl.unwrap_or(text.len());
        let end = if text[start..raw_end].ends_with('\r') { raw_end - 1 } else { raw_end };
        out.push(Line { start, end, next: nl.map_or(text.len(), |i| i + 1) });
        match nl {
            Some(i) => start = i + 1,
            None => break,
        }
    }
    out
}

/// `#if` ... `#endif`: these lines keep the indentation they were written with
/// (Unity's code puts them at column 0 in functions and indents them elsewhere).
fn is_conditional(name: &str) -> bool {
    matches!(name, "if" | "ifdef" | "ifndef" | "elif" | "else" | "endif")
}

/// How a line is reformatted.
enum Plan {
    /// Indentation kept (a `\` continuation, `#if` / `#else` / `#endif`).
    Keep,
    /// Re-indented to this level.
    Level(usize),
    /// Inside a multi-line comment begun on line `.0`: moved like that line.
    InComment(usize),
}

/// Indentation of every line, from the lexemes.
fn plan(doc: &Doc, lines: &[Line]) -> Vec<Plan> {
    let text = doc.text;
    let line_of = |offset: usize| lines.partition_point(|l| l.next <= offset).min(lines.len() - 1);
    let mut first: Vec<Option<Lexeme>> = vec![None; lines.len()];
    let mut comment_from: Vec<Option<usize>> = vec![None; lines.len()];
    for l in &doc.lexemes {
        let li = line_of(l.start);
        if first[li].is_none() {
            first[li] = Some(*l);
        }
        // A lexeme over several lines (a block comment): the lines after its first.
        let last = line_of(l.end.saturating_sub(1).max(l.start));
        for c in comment_from.iter_mut().take(last + 1).skip(li + 1) {
            *c = Some(li);
        }
    }

    let mut level: isize = 0;
    // `#if` nesting: (level at `#if`, level at the end of the first branch).
    let mut conds: Vec<(isize, Option<isize>)> = Vec::new();
    let mut plans = Vec::with_capacity(lines.len());
    let mut lex = doc.lexemes.iter().peekable();
    for (i, line) in lines.iter().enumerate() {
        let continued = i > 0 && text[lines[i - 1].start..lines[i - 1].end].ends_with('\\');
        plans.push(if continued {
            Plan::Keep
        } else if let Some(from) = comment_from[i] {
            Plan::InComment(from)
        } else {
            let closer = first[i].is_some_and(|l| {
                (l.kind == Kind::Punct && matches!(l.text(text), "}" | ")" | "]")) || (l.kind == Kind::Ident && closes(l.text(text)))
            });
            let conditional = first[i].is_some_and(|l| l.kind == Kind::Directive && is_conditional(directive_name(l.text(text))));
            if conditional { Plan::Keep } else { Plan::Level((level - closer as isize).max(0) as usize) }
        });
        // The level after this line.
        while let Some(l) = lex.next_if(|l| l.start < line.next) {
            if l.kind == Kind::Directive {
                match directive_name(l.text(text)) {
                    "if" | "ifdef" | "ifndef" => conds.push((level, None)),
                    "elif" | "else" => {
                        if let Some(c) = conds.last_mut() {
                            c.1.get_or_insert(level);
                            level = c.0;
                        }
                    }
                    "endif" => {
                        if let Some((_, Some(end))) = conds.pop() {
                            level = end;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            if l.in_directive || l.kind == Kind::Comment {
                continue;
            }
            let w = l.text(text);
            match l.kind {
                Kind::Punct if matches!(w, "{" | "(" | "[") => level += 1,
                Kind::Punct if matches!(w, "}" | ")" | "]") => level -= 1,
                Kind::Ident if opens(w) => level += 1,
                Kind::Ident if closes(w) => level -= 1,
                _ => {}
            }
            level = level.max(0);
        }
    }
    plans
}

/// The line's text after its indentation, with comma and `=` spacing fixed.
fn body(doc: &Doc, line: &Line) -> String {
    let text = doc.text;
    let content = &text[line.start..line.end];
    let trimmed = content.trim();
    let from = doc.lexemes.partition_point(|l| l.start < line.start);
    let to = doc.lexemes.partition_point(|l| l.start < line.end);
    let on_line: Vec<&Lexeme> = doc.lexemes[from..to].iter().collect();
    // Leave lines with a directive or a lexeme running past the line end as they are.
    let plain = !on_line.is_empty() && on_line.iter().all(|l| l.end <= line.end && !l.in_directive && l.kind != Kind::Directive);
    if !plain {
        return trimmed.to_string();
    }
    let shaderlab_eq = |l: &Lexeme| l.is_punct(text, "=") && !doc.in_hlsl(l.start);
    let mut out = String::new();
    for (k, l) in on_line.iter().enumerate() {
        if k > 0 {
            let prev = on_line[k - 1];
            let gap = &text[prev.end..l.start];
            let fixed = if l.is_punct(text, ",") {
                ""
            } else if l.kind == Kind::Comment {
                gap
            } else if prev.is_punct(text, ",") || shaderlab_eq(prev) || shaderlab_eq(l) {
                " "
            } else {
                gap
            };
            out.push_str(fixed);
        }
        out.push_str(l.text(text));
    }
    out
}

/// Edits reformatting `doc`, or only the lines `range` (inclusive line numbers) touches.
pub fn format(doc: &Doc, options: Options, range: Option<Range<u32>>) -> Vec<Edit> {
    let text = doc.text;
    if text.is_empty() {
        return Vec::new();
    }
    let lines = lines(text);
    let plans = plan(doc, &lines);
    let in_range = |i: usize| range.as_ref().is_none_or(|r| r.start as usize <= i && i <= r.end as usize);
    let whole = range.is_none();
    let has_content = |l: &Line| !text[l.start..l.end].trim().is_empty();
    let first_content = lines.iter().position(has_content);
    let last_content = lines.iter().rposition(has_content);

    let mut edits = Vec::new();
    let mut deltas: Vec<isize> = vec![0; lines.len()];
    let mut blanks = 0;
    for (i, line) in lines.iter().enumerate() {
        let content = &text[line.start..line.end];
        let blank = content.trim().is_empty();
        // Blank lines: at most MAX_BLANK_LINES in a row; none at the start or the end.
        if blank {
            blanks += 1;
            let outside = first_content.is_none_or(|f| i < f) || last_content.is_none_or(|l| i > l);
            if whole && (blanks > MAX_BLANK_LINES || outside) && line.next > line.start {
                edits.push(Edit { range: line.start..line.next, text: String::new() });
                continue;
            }
            if !content.is_empty() && in_range(i) {
                edits.push(Edit { range: line.start..line.end, text: String::new() });
            }
            continue;
        }
        blanks = 0;
        if !in_range(i) {
            continue;
        }
        let old_ws = &content[..content.len() - content.trim_start().len()];
        let new = match plans[i] {
            Plan::Keep => content.trim_end().to_string(),
            Plan::Level(level) => {
                let indent = options.indent(level);
                deltas[i] = options.columns(&indent) as isize - options.columns(old_ws) as isize;
                format!("{indent}{}", body(doc, line))
            }
            Plan::InComment(from) => {
                let cols = (options.columns(old_ws) as isize + deltas[from]).max(0) as usize;
                deltas[i] = deltas[from];
                format!("{}{}", options.whitespace(cols), content.trim())
            }
        };
        if new != content {
            edits.push(Edit { range: line.start..line.end, text: new });
        }
    }
    // One newline at the end.
    // One newline at the end, when the last line with text has none.
    if whole && last_content.is_some_and(|l| lines[l].next == text.len() && !text.ends_with('\n')) {
        edits.push(Edit { range: text.len()..text.len(), text: "\n".into() });
    }
    // In line order; each edit stays within its own line, so none overlap.
    edits.sort_by_key(|e| (e.range.start, e.range.end));
    edits
}

/// Applies `edits` (as the host would), for tests.
#[cfg(test)]
pub fn apply(text: &str, edits: &[Edit]) -> String {
    let mut out = text.to_string();
    for e in edits.iter().rev() {
        out.replace_range(e.range.clone(), &e.text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::Lang;

    const OPTS: Options = Options { tab_size: 4, insert_spaces: true };

    fn fmt(src: &str, lang: Lang) -> String {
        let doc = Doc::new(src, lang);
        apply(src, &format(&doc, OPTS, None))
    }

    const MESSY: &str = "Shader \"Custom/T\"\n{\nProperties\n{\n[MainTexture] _BaseMap(\"Base Map\" ,2D)=\"white\" {}\n  _BaseColor (\"Color\", Color) = (1,1,1,1)   \n}\n\n\n\n\nSubShader\n{\n        Tags { \"RenderType\"=\"Opaque\" \"RenderPipeline\" = \"UniversalPipeline\" }\nPass\n{\nHLSLPROGRAM\n#pragma vertex vert\n  #include \"Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl\"\nCBUFFER_START(UnityPerMaterial)\nhalf4 _BaseColor;\nCBUFFER_END\n/* a\n   b */\nfloat4 vert(float4 p : POSITION) : SV_POSITION\n{\n#if defined(A)\nif (p.x > 0) {\n#else\nif (p.y > 0) {\n#endif\nreturn max(p,\nfloat4(0,0,0,0));\n}\nreturn p;\n}\nENDHLSL\n}\n}\n}";

    const NEAT: &str = "Shader \"Custom/T\"\n{\n    Properties\n    {\n        [MainTexture] _BaseMap(\"Base Map\", 2D) = \"white\" {}\n        _BaseColor (\"Color\", Color) = (1, 1, 1, 1)\n    }\n\n\n    SubShader\n    {\n        Tags { \"RenderType\" = \"Opaque\" \"RenderPipeline\" = \"UniversalPipeline\" }\n        Pass\n        {\n            HLSLPROGRAM\n            #pragma vertex vert\n            #include \"Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl\"\n            CBUFFER_START(UnityPerMaterial)\n                half4 _BaseColor;\n            CBUFFER_END\n            /* a\n               b */\n            float4 vert(float4 p : POSITION) : SV_POSITION\n            {\n#if defined(A)\n                if (p.x > 0) {\n#else\n                if (p.y > 0) {\n#endif\n                    return max(p,\n                        float4(0, 0, 0, 0));\n                }\n                return p;\n            }\n            ENDHLSL\n        }\n    }\n}\n";

    #[test]
    fn reformats_a_shader() {
        assert_eq!(fmt(MESSY, Lang::ShaderLab), NEAT);
    }

    #[test]
    fn idempotent() {
        assert_eq!(fmt(NEAT, Lang::ShaderLab), NEAT);
        let doc = Doc::new(NEAT, Lang::ShaderLab);
        assert!(format(&doc, OPTS, None).is_empty());
    }

    #[test]
    fn tabs_hlsl_and_macro_continuations() {
        let src = "#define ADD(a,b) \\\n      ((a)+(b))\nstruct S {\nfloat x; // c\n};\n";
        let tabs = Options { tab_size: 4, insert_spaces: false };
        let doc = Doc::new(src, Lang::Hlsl);
        let out = apply(src, &format(&doc, tabs, None));
        assert_eq!(out, "#define ADD(a,b) \\\n      ((a)+(b))\nstruct S {\n\tfloat x; // c\n};\n");
    }

    #[test]
    fn conditional_directives_keep_their_place() {
        let src = "void f()\n{\n#if A\nfloat a;\n    #else   \n  float b;\n        #endif\n}\n";
        assert_eq!(fmt(src, Lang::Hlsl), "void f()\n{\n#if A\n    float a;\n    #else\n    float b;\n        #endif\n}\n");
    }

    #[test]
    fn range_touches_only_its_lines() {
        let src = "struct S\n{\nfloat a;\nfloat b;\n}  \n";
        let doc = Doc::new(src, Lang::Hlsl);
        let out = apply(src, &format(&doc, OPTS, Some(2..2)));
        assert_eq!(out, "struct S\n{\n    float a;\nfloat b;\n}  \n");
    }

    #[test]
    fn trailing_blank_lines_and_final_newline() {
        assert_eq!(fmt("float a;\n\n\n", Lang::Hlsl), "float a;\n");
        assert_eq!(fmt("float a;", Lang::Hlsl), "float a;\n");
        assert_eq!(fmt("\n\nfloat a;\n", Lang::Hlsl), "float a;\n");
        assert_eq!(fmt("float a;\r\n  float b;\r\n", Lang::Hlsl), "float a;\r\nfloat b;\r\n");
        assert_eq!(fmt("float a;\n   ", Lang::Hlsl), "float a;\n");
        assert_eq!(fmt("float a;\n\n\n\n\nfloat b;\n", Lang::Hlsl), "float a;\n\n\nfloat b;\n");
    }
}

/// `SHADER_DIR=<dir> cargo test corpus -- --ignored --nocapture`: formats every
/// shader file under the directory and checks only whitespace changes and that a
/// second pass changes nothing.
#[cfg(test)]
mod corpus {
    use super::*;
    use crate::analysis::Lang;
    use std::path::Path;

    fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if matches!(p.extension().and_then(|e| e.to_str()), Some("shader" | "hlsl" | "cginc" | "compute" | "hlsli")) {
                out.push(p);
            }
        }
    }

    #[test]
    #[ignore]
    fn corpus() {
        let Ok(dir) = std::env::var("SHADER_DIR") else { return };
        let mut files = Vec::new();
        walk(Path::new(&dir), &mut files);
        let opts = Options { tab_size: 4, insert_spaces: true };
        let (mut edit_count, mut total_lines, mut failures) = (0usize, 0usize, Vec::new());
        let start = std::time::Instant::now();
        for f in &files {
            let Ok(src) = std::fs::read_to_string(f) else { continue };
            let lang = if f.extension().is_some_and(|e| e == "shader") { Lang::ShaderLab } else { Lang::Hlsl };
            let edits = format(&Doc::new(&src, lang), opts, None);
            let once = apply(&src, &edits);
            let strip = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
            if strip(&once) != strip(&src) {
                failures.push(format!("non-whitespace change: {}", f.display()));
            }
            let twice = apply(&once, &format(&Doc::new(&once, lang), opts, None));
            if twice != once {
                failures.push(format!("not idempotent: {}", f.display()));
            }
            total_lines += src.lines().count();
            edit_count += edits.len();
        }
        println!("{} files, {total_lines} lines, {edit_count} line edits, {:?}", files.len(), start.elapsed());
        for f in &failures {
            println!("{f}");
        }
        assert!(failures.is_empty());
    }
}

