//! Per-document analysis: where the HLSL is, highlighting, declarations,
//! structure and folding. Offsets are UTF-8 byte offsets into the text.

use crate::data;
use crate::lexer::{self, Kind, Lexeme, directive_name};
use openidea_plugin::syntax::{Fold, FoldKind, Highlight, Symbol, SymbolKind, Token, bracket_folds};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    ShaderLab,
    Hlsl,
}

impl Lang {
    pub fn from_id(language: &str) -> Self {
        if language == "shaderlab" { Lang::ShaderLab } else { Lang::Hlsl }
    }
}

/// Block keywords that open HLSL inside ShaderLab, with their closing keyword.
const BLOCKS: &[(&str, &str)] = &[
    ("HLSLPROGRAM", "ENDHLSL"),
    ("HLSLINCLUDE", "ENDHLSL"),
    ("CGPROGRAM", "ENDCG"),
    ("CGINCLUDE", "ENDCG"),
    ("GLSLPROGRAM", "ENDGLSL"),
    ("GLSLINCLUDE", "ENDGLSL"),
];

/// A block of HLSL inside a ShaderLab file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// `HLSLPROGRAM` ... `ENDHLSL` (the keywords included).
    pub outer: Range<usize>,
    /// The code between the keywords.
    pub inner: Range<usize>,
    pub opener: String,
}

pub struct Doc<'a> {
    pub text: &'a str,
    pub lang: Lang,
    pub lexemes: Vec<Lexeme>,
    /// HLSL ranges: the whole text for HLSL files, the blocks for ShaderLab.
    pub hlsl: Vec<Range<usize>>,
    pub blocks: Vec<Block>,
}

impl<'a> Doc<'a> {
    pub fn new(text: &'a str, lang: Lang) -> Self {
        let lexemes = lexer::lex(text);
        let blocks = if lang == Lang::ShaderLab { find_blocks(text, &lexemes) } else { Vec::new() };
        let hlsl = match lang {
            Lang::Hlsl => vec![0..text.len()],
            Lang::ShaderLab => blocks.iter().map(|b| b.inner.clone()).collect(),
        };
        Doc { text, lang, lexemes, hlsl, blocks }
    }

    pub fn in_hlsl(&self, offset: usize) -> bool {
        self.hlsl.iter().any(|r| r.start <= offset && offset <= r.end)
    }

    /// The lexemes inside `range`, comments excluded.
    pub fn code_in(&self, range: &Range<usize>) -> Vec<Lexeme> {
        self.lexemes
            .iter()
            .copied()
            .filter(|l| l.kind != Kind::Comment && l.start >= range.start && l.end <= range.end)
            .collect()
    }

    /// Code lexemes of the ShaderLab level (outside every HLSL block).
    pub fn shaderlab_code(&self) -> Vec<Lexeme> {
        self.lexemes
            .iter()
            .copied()
            .filter(|l| l.kind != Kind::Comment && !self.blocks.iter().any(|b| b.inner.start <= l.start && l.end <= b.inner.end))
            .collect()
    }
}

fn find_blocks(text: &str, lexemes: &[Lexeme]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, usize, &str, &str)> = None; // (outer start, inner start, opener, closer)
    for l in lexemes {
        if l.kind != Kind::Ident {
            continue;
        }
        let word = l.text(text);
        match open {
            None => {
                if let Some((opener, closer)) = BLOCKS.iter().find(|(o, _)| *o == word) {
                    open = Some((l.start, l.end, opener, closer));
                }
            }
            Some((outer, inner, opener, closer)) => {
                if word == closer {
                    blocks.push(Block { outer: outer..l.end, inner: inner..l.start, opener: opener.to_string() });
                    open = None;
                }
            }
        }
    }
    if let Some((outer, inner, opener, _)) = open {
        // Unterminated: the rest of the file is HLSL.
        blocks.push(Block { outer: outer..text.len(), inner: inner..text.len(), opener: opener.to_string() });
    }
    blocks
}

// --- declarations ----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclKind {
    Shader,
    PropertiesBlock,
    Property,
    SubShader,
    Pass,
    Block,
    Function,
    Struct,
    Field,
    CBuffer,
    Variable,
    Macro,
}

impl DeclKind {
    pub fn symbol_kind(self) -> SymbolKind {
        match self {
            DeclKind::Shader => SymbolKind::Module,
            DeclKind::PropertiesBlock => SymbolKind::Namespace,
            DeclKind::Property => SymbolKind::Property,
            DeclKind::SubShader => SymbolKind::Class,
            DeclKind::Pass => SymbolKind::Method,
            DeclKind::Block => SymbolKind::Namespace,
            DeclKind::Function => SymbolKind::Function,
            DeclKind::Struct => SymbolKind::Struct,
            DeclKind::Field => SymbolKind::Field,
            DeclKind::CBuffer => SymbolKind::Namespace,
            DeclKind::Variable => SymbolKind::Variable,
            DeclKind::Macro => SymbolKind::Macro,
        }
    }

    /// Declarations worth navigating to by name.
    pub fn is_named_code(self) -> bool {
        matches!(self, DeclKind::Property | DeclKind::Function | DeclKind::Struct | DeclKind::Field | DeclKind::Variable | DeclKind::Macro | DeclKind::CBuffer)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decl {
    pub name: String,
    pub kind: DeclKind,
    pub detail: Option<String>,
    pub range: Range<usize>,
    pub name_range: Range<usize>,
    pub parent: Option<usize>,
}

/// Every declaration of the document, parents before children.
pub fn declarations(doc: &Doc) -> Vec<Decl> {
    match doc.lang {
        Lang::Hlsl => {
            let mut out = Vec::new();
            hlsl_declarations(doc, &(0..doc.text.len()), None, &mut out);
            out
        }
        Lang::ShaderLab => shaderlab_declarations(doc),
    }
}

fn unquote(s: &str) -> &str {
    s.trim_matches('"')
}

fn shaderlab_declarations(doc: &Doc) -> Vec<Decl> {
    let text = doc.text;
    let code = doc.shaderlab_code();
    let mut out: Vec<Decl> = Vec::new();
    // Open braces: (index of the declaration it opens, if any).
    let mut stack: Vec<Option<usize>> = Vec::new();
    let mut pending: Option<usize> = None;
    let mut in_properties = false;
    let mut i = 0;
    while i < code.len() {
        let l = code[i];
        let word = l.text(text);
        if l.is_punct(text, "{") {
            stack.push(pending.take());
            if let Some(&Some(d)) = stack.last()
                && out[d].kind == DeclKind::PropertiesBlock
            {
                in_properties = true;
            }
            i += 1;
            continue;
        }
        if l.is_punct(text, "}") {
            if let Some(Some(d)) = stack.pop() {
                out[d].range.end = l.end;
                if out[d].kind == DeclKind::PropertiesBlock {
                    in_properties = false;
                }
            }
            i += 1;
            continue;
        }
        let parent = stack.iter().rev().flatten().next().copied();
        if l.kind == Kind::Ident {
            let kind = match word {
                "Shader" => Some(DeclKind::Shader),
                "Properties" => Some(DeclKind::PropertiesBlock),
                "SubShader" => Some(DeclKind::SubShader),
                "Pass" if code.get(i + 1).is_some_and(|n| n.is_punct(text, "{")) => Some(DeclKind::Pass),
                _ => None,
            };
            if let Some(kind) = kind {
                let (name, name_range) = match kind {
                    DeclKind::Shader => match code.get(i + 1) {
                        Some(s) if s.kind == Kind::Str => (unquote(s.text(text)).to_string(), s.start..s.end),
                        _ => ("Shader".to_string(), l.start..l.end),
                    },
                    _ => (word.to_string(), l.start..l.end),
                };
                out.push(Decl { name, kind, detail: None, range: l.start..l.end, name_range, parent });
                pending = Some(out.len() - 1);
                i += 1;
                continue;
            }
            // `Name "Forward"` names the enclosing pass.
            if word == "Name"
                && let Some(s) = code.get(i + 1).filter(|s| s.kind == Kind::Str)
                && let Some(p) = parent.filter(|&p| out[p].kind == DeclKind::Pass)
            {
                out[p].name = unquote(s.text(text)).to_string();
                out[p].name_range = s.start..s.end;
            }
            // `"LightMode" = "UniversalForward"` → detail of the pass.
            if in_properties && word.starts_with('_') && code.get(i + 1).is_some_and(|n| n.is_punct(text, "(")) {
                let display = code.get(i + 2).filter(|s| s.kind == Kind::Str).map(|s| unquote(s.text(text)).to_string());
                let ty = code.get(i + 4).map(|t| t.text(text).to_string());
                let end = code[i..].iter().find(|n| n.is_punct(text, ")")).map_or(l.end, |n| n.end);
                let detail = match (ty, display) {
                    (Some(t), Some(d)) => Some(format!("{t} \u{2014} {d}")),
                    (Some(t), None) => Some(t),
                    _ => None,
                };
                out.push(Decl { name: word.to_string(), kind: DeclKind::Property, detail, range: l.start..end, name_range: l.start..l.end, parent });
            }
        }
        if l.kind == Kind::Str
            && unquote(word) == "LightMode"
            && let Some(v) = code.get(i + 2).filter(|v| v.kind == Kind::Str)
            && let Some(p) = stack.iter().rev().flatten().copied().find(|&p| out[p].kind == DeclKind::Pass)
        {
            out[p].detail = Some(unquote(v.text(text)).to_string());
        }
        // An HLSL block: its own node with the HLSL declarations under it.
        if l.kind == Kind::Ident
            && let Some(block) = doc.blocks.iter().find(|b| b.outer.start == l.start)
        {
            out.push(Decl {
                name: block.opener.clone(),
                kind: DeclKind::Block,
                detail: None,
                range: block.outer.clone(),
                name_range: l.start..l.end,
                parent,
            });
            let me = out.len() - 1;
            hlsl_declarations(doc, &block.inner, Some(me), &mut out);
        }
        i += 1;
    }
    out
}

const TEXTURE_MACROS: &[&str] = &[
    "TEXTURE2D", "TEXTURE2D_ARRAY", "TEXTURE2D_X", "TEXTURE2D_FLOAT", "TEXTURE2D_HALF", "TEXTURE3D",
    "TEXTURECUBE", "TEXTURECUBE_ARRAY", "SAMPLER", "SAMPLER_CMP", "TEXTURE2D_SHADOW", "UNITY_DECLARE_TEX2D",
    "UNITY_DECLARE_DEPTH_TEXTURE",
];

const MODIFIERS: &[&str] = &["static", "inline", "const", "uniform", "extern", "precise", "groupshared", "volatile", "nointerpolation", "linear", "centroid", "noperspective", "sample", "row_major", "column_major"];

fn hlsl_declarations(doc: &Doc, range: &Range<usize>, parent: Option<usize>, out: &mut Vec<Decl>) {
    let text = doc.text;
    let code = doc.code_in(range);
    let mut depth = 0usize;
    let mut cbuffer: Option<usize> = None; // CBUFFER_START ... CBUFFER_END
    let mut i = 0;
    while i < code.len() {
        let l = code[i];
        let word = l.text(text);
        match l.kind {
            Kind::Directive => {
                if directive_name(word) == "define"
                    && let Some(n) = code.get(i + 1).filter(|n| n.kind == Kind::Ident && n.in_directive)
                {
                    let line_end = text[n.end..].find('\n').map_or(text.len(), |p| n.end + p);
                    let value = text[n.end..line_end].trim().trim_end_matches('\\').trim();
                    out.push(Decl {
                        name: n.text(text).to_string(),
                        kind: DeclKind::Macro,
                        detail: (!value.is_empty()).then(|| value.chars().take(80).collect()),
                        range: l.start..line_end,
                        name_range: n.start..n.end,
                        parent,
                    });
                }
                // Skip the rest of the directive.
                i += 1;
                while i < code.len() && code[i].in_directive {
                    i += 1;
                }
                continue;
            }
            Kind::Punct if word == "{" => depth += 1,
            Kind::Punct if word == "}" => depth = depth.saturating_sub(1),
            Kind::Ident if depth == 0 => {
                if word == "CBUFFER_START" {
                    let name = code.get(i + 2).filter(|n| n.kind == Kind::Ident);
                    let (n, nr) = name.map_or(("CBUFFER".to_string(), l.start..l.end), |n| (n.text(text).to_string(), n.start..n.end));
                    out.push(Decl { name: n, kind: DeclKind::CBuffer, detail: Some("CBUFFER".into()), range: l.start..l.end, name_range: nr, parent });
                    cbuffer = Some(out.len() - 1);
                    i += 1;
                    continue;
                }
                if word == "CBUFFER_END" {
                    if let Some(c) = cbuffer.take() {
                        out[c].range.end = l.end;
                    }
                    i += 1;
                    continue;
                }
                if (word == "struct" || word == "cbuffer" || word == "tbuffer")
                    && let Some(n) = code.get(i + 1).filter(|n| n.kind == Kind::Ident)
                {
                    let open = code[i + 1..].iter().position(|t| t.is_punct(text, "{") || t.is_punct(text, ";")).map(|p| p + i + 1);
                    if let Some(open) = open.filter(|&o| code[o].is_punct(text, "{")) {
                        let close = matching(text, &code, open);
                        let end = close.map_or(range.end, |c| code[c].end);
                        let kind = if word == "struct" { DeclKind::Struct } else { DeclKind::CBuffer };
                        out.push(Decl { name: n.text(text).to_string(), kind, detail: None, range: l.start..end, name_range: n.start..n.end, parent });
                        let me = out.len() - 1;
                        let child = if kind == DeclKind::Struct { DeclKind::Field } else { DeclKind::Variable };
                        let last = close.unwrap_or(code.len());
                        members(text, &code[open + 1..last], child, Some(me), out);
                        i = last + 1;
                        continue;
                    }
                }
                if TEXTURE_MACROS.contains(&word)
                    && code.get(i + 1).is_some_and(|p| p.is_punct(text, "("))
                    && let Some(n) = code.get(i + 2).filter(|n| n.kind == Kind::Ident)
                {
                    let par = cbuffer.or(parent);
                    out.push(Decl { name: n.text(text).to_string(), kind: DeclKind::Variable, detail: Some(word.to_string()), range: l.start..n.end, name_range: n.start..n.end, parent: par });
                    i += 3;
                    continue;
                }
                // `[modifiers] Type Name (` → function; `[modifiers] Type Name [;=[:]` → variable.
                let mut j = i;
                while code.get(j).is_some_and(|t| t.kind == Kind::Ident && MODIFIERS.contains(&t.text(text))) {
                    j += 1;
                }
                if let Some(ty) = code.get(j)
                    && ty.kind == Kind::Ident
                    && !data::HLSL_KEYWORDS.contains(&ty.text(text))
                {
                    let ty_text = generic_type(text, &code, j);
                    if let Some(next) = code.get(j + 1 + ty_text.1)
                        && next.kind == Kind::Ident
                    {
                        let name = *next;
                        let after = code.get(j + 2 + ty_text.1);
                        if after.is_some_and(|a| a.is_punct(text, "(")) {
                            let open_paren = j + 2 + ty_text.1;
                            let close_paren = matching(text, &code, open_paren);
                            let mut k = close_paren.map_or(code.len(), |c| c + 1);
                            // `: SV_Target`
                            if code.get(k).is_some_and(|c| c.is_punct(text, ":")) {
                                k += 2;
                            }
                            if code.get(k).is_some_and(|b| b.is_punct(text, "{")) {
                                let close = matching(text, &code, k);
                                let end = close.map_or(range.end, |c| code[c].end);
                                let sig_end = close_paren.map_or(name.end, |c| code[c].end);
                                let signature = collapse(&text[code[i].start..sig_end]);
                                out.push(Decl {
                                    name: name.text(text).to_string(),
                                    kind: DeclKind::Function,
                                    detail: Some(signature),
                                    range: code[i].start..end,
                                    name_range: name.start..name.end,
                                    parent,
                                });
                                i = close.map_or(code.len(), |c| c + 1);
                                continue;
                            }
                        } else if after.is_some_and(|a| a.is_punct(text, ";") || a.is_punct(text, "=") || a.is_punct(text, "[") || a.is_punct(text, ":")) {
                            let par = cbuffer.or(parent);
                            let end = code[j..].iter().find(|t| t.is_punct(text, ";")).map_or(name.end, |t| t.end);
                            out.push(Decl { name: name.text(text).to_string(), kind: DeclKind::Variable, detail: Some(ty_text.0), range: code[i].start..end, name_range: name.start..name.end, parent: par });
                        }
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
}

/// The type starting at `code[j]`, with a template argument list if any
/// (`StructuredBuffer<Particle>`): (text, number of lexemes after the first).
fn generic_type(text: &str, code: &[Lexeme], j: usize) -> (String, usize) {
    let first = code[j];
    if code.get(j + 1).is_some_and(|t| t.is_punct(text, "<"))
        && let Some(close) = code[j + 1..].iter().position(|t| t.is_punct(text, ">"))
    {
        let end = code[j + 1 + close].end;
        return (collapse(&text[first.start..end]), close + 1);
    }
    (first.text(text).to_string(), 0)
}

/// Struct fields / cbuffer variables: `[mods] Type name [: SEMANTIC];`.
fn members(text: &str, code: &[Lexeme], kind: DeclKind, parent: Option<usize>, out: &mut Vec<Decl>) {
    let mut start = 0;
    for (idx, t) in code.iter().enumerate() {
        if !t.is_punct(text, ";") {
            continue;
        }
        let stmt = &code[start..idx];
        start = idx + 1;
        // The name is the last identifier before `:` / `[` / `=`.
        let cut = stmt.iter().position(|s| s.is_punct(text, ":") || s.is_punct(text, "[") || s.is_punct(text, "=")).unwrap_or(stmt.len());
        let head = &stmt[..cut];
        let idents: Vec<&Lexeme> = head.iter().filter(|s| s.kind == Kind::Ident && !MODIFIERS.contains(&s.text(text))).collect();
        if idents.len() < 2 {
            continue;
        }
        let name = idents[idents.len() - 1];
        let ty = idents[idents.len() - 2].text(text);
        let semantic = stmt.get(cut + 1).filter(|_| stmt.get(cut).is_some_and(|c| c.is_punct(text, ":"))).map(|s| s.text(text));
        let detail = match semantic {
            Some(s) => format!("{ty} : {s}"),
            None => ty.to_string(),
        };
        out.push(Decl { name: name.text(text).to_string(), kind, detail: Some(detail), range: stmt[0].start..t.end, name_range: name.start..name.end, parent });
    }
}

/// Index of the lexeme closing the bracket at `code[open]`.
fn matching(text: &str, code: &[Lexeme], open: usize) -> Option<usize> {
    let o = code[open].text(text);
    let c = match o {
        "(" => ")",
        "{" => "}",
        "[" => "]",
        _ => return None,
    };
    let mut depth = 0;
    for (k, t) in code.iter().enumerate().skip(open) {
        if t.kind != Kind::Punct {
            continue;
        }
        let s = t.text(text);
        if s == o {
            depth += 1;
        } else if s == c {
            depth -= 1;
            if depth == 0 {
                return Some(k);
            }
        }
    }
    None
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn outline(decls: &[Decl]) -> Vec<Symbol> {
    decls
        .iter()
        .map(|d| Symbol {
            name: d.name.clone(),
            detail: d.detail.clone(),
            kind: d.kind.symbol_kind(),
            range: d.range.clone(),
            name_range: d.name_range.clone(),
            parent: d.parent,
        })
        .collect()
}

// --- highlighting ----------------------------------------------------------------

pub fn highlights(doc: &Doc, decls: &[Decl]) -> Vec<Token> {
    let text = doc.text;
    let structs: Vec<&str> = decls.iter().filter(|d| d.kind == DeclKind::Struct).map(|d| d.name.as_str()).collect();
    let mut tokens = Vec::with_capacity(doc.lexemes.len());
    let lex = &doc.lexemes;
    // Index of the previous / next code lexeme.
    let code_idx: Vec<usize> = (0..lex.len()).filter(|&k| lex[k].kind != Kind::Comment).collect();
    let mut pos_in_code = vec![usize::MAX; lex.len()];
    for (ci, &k) in code_idx.iter().enumerate() {
        pos_in_code[k] = ci;
    }
    let prev = |k: usize| -> Option<&Lexeme> {
        let ci = pos_in_code[k];
        (ci != usize::MAX && ci > 0).then(|| &lex[code_idx[ci - 1]])
    };
    let next = |k: usize| -> Option<&Lexeme> {
        let ci = pos_in_code[k];
        code_idx.get(ci.wrapping_add(1)).map(|&n| &lex[n])
    };
    // The directive whose line a lexeme is on.
    let mut directive: Option<&str> = None;
    let mut directive_arg = 0usize;
    for (k, l) in lex.iter().enumerate() {
        let word = l.text(text);
        if l.kind == Kind::Directive {
            directive = Some(directive_name(word));
            directive_arg = 0;
        } else if !l.in_directive {
            directive = None;
        }
        let hlsl = doc.in_hlsl(l.start);
        let kind = match l.kind {
            Kind::Comment => Some(if word.starts_with("///") || word.starts_with("/**") { Highlight::DocComment } else { Highlight::Comment }),
            Kind::Str => Some(Highlight::String),
            Kind::Directive => Some(Highlight::Macro),
            Kind::Number => {
                if !hlsl && data::PROPERTY_TYPES.contains(&word) { Some(Highlight::Type) } else { Some(Highlight::Number) }
            }
            Kind::Punct => None,
            Kind::Ident if l.in_directive && directive.is_some() => {
                directive_arg += 1;
                match directive.unwrap_or_default() {
                    "pragma" if directive_arg == 1 => Some(Highlight::Keyword),
                    "pragma" => {
                        let pragma = prev_pragma_name(text, lex, k);
                        if matches!(pragma, "vertex" | "fragment" | "geometry" | "hull" | "domain" | "kernel") {
                            Some(Highlight::Function)
                        } else if data::is_type(word) || word.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                            None
                        } else {
                            Some(Highlight::Constant)
                        }
                    }
                    "define" if directive_arg == 1 => Some(Highlight::Macro),
                    "if" | "ifdef" | "ifndef" | "elif" | "undef" => Some(if word == "defined" { Highlight::Keyword } else { Highlight::Constant }),
                    _ => classify_hlsl(text, word, prev(k), next(k), &structs),
                }
            }
            Kind::Ident if hlsl => classify_hlsl(text, word, prev(k), next(k), &structs),
            Kind::Ident => classify_shaderlab(text, word, prev(k)),
        };
        if let Some(kind) = kind {
            tokens.push(Token { range: l.start..l.end, kind });
        }
    }
    tokens
}

fn prev_pragma_name<'t>(text: &'t str, lex: &[Lexeme], k: usize) -> &'t str {
    // The first identifier after the `#pragma` directive on this line.
    let d = lex[..k].iter().rposition(|l| l.kind == Kind::Directive);
    d.and_then(|d| lex.get(d + 1)).filter(|l| l.kind == Kind::Ident).map_or("", |l| l.text(text))
}

fn is_macro_case(word: &str) -> bool {
    word.len() > 1
        && word.bytes().any(|b| b.is_ascii_uppercase())
        && word.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

fn classify_hlsl(text: &str, word: &str, prev: Option<&Lexeme>, next: Option<&Lexeme>, structs: &[&str]) -> Option<Highlight> {
    let prev_is = |s: &str| prev.is_some_and(|p| p.is_punct(text, s));
    let next_is = |s: &str| next.is_some_and(|n| n.is_punct(text, s));
    if prev_is(".") {
        return Some(if next_is("(") { Highlight::FunctionCall } else { Highlight::Property });
    }
    if prev_is(":") && data::is_semantic(word) {
        return Some(Highlight::Attribute);
    }
    if data::HLSL_KEYWORDS.contains(&word) {
        return Some(Highlight::Keyword);
    }
    if data::is_type(word) || structs.contains(&word) {
        return Some(Highlight::Type);
    }
    if next_is("(") {
        let after_type = prev.is_some_and(|p| p.kind == Kind::Ident && (data::is_type(p.text(text)) || structs.contains(&p.text(text))));
        if after_type {
            return Some(Highlight::Function);
        }
        if data::find(data::INTRINSICS, word).is_some() || data::find(data::UNITY, word).is_some() {
            return Some(Highlight::Builtin);
        }
        if is_macro_case(word) {
            return Some(Highlight::Macro);
        }
        return Some(Highlight::FunctionCall);
    }
    if data::find(data::UNITY, word).is_some() {
        return Some(Highlight::Builtin);
    }
    if is_macro_case(word) {
        return Some(Highlight::Macro);
    }
    None
}

fn classify_shaderlab(text: &str, word: &str, prev: Option<&Lexeme>) -> Option<Highlight> {
    if prev.is_some_and(|p| p.is_punct(text, "[")) && data::PROPERTY_ATTRIBUTES.contains(&word) {
        return Some(Highlight::Attribute);
    }
    if data::SHADERLAB_KEYWORDS.contains(&word) || data::SHADERLAB_COMMANDS.contains(&word) {
        return Some(Highlight::Keyword);
    }
    if data::SHADERLAB_VALUES.contains(&word) {
        return Some(Highlight::Constant);
    }
    if data::PROPERTY_TYPES.contains(&word) {
        return Some(Highlight::Type);
    }
    if word.starts_with('_') {
        return Some(Highlight::Property);
    }
    None
}

// --- folding ---------------------------------------------------------------------

pub fn folding(doc: &Doc) -> Vec<Fold> {
    let text = doc.text;
    let skip: Vec<Range<usize>> = doc.lexemes.iter().filter(|l| matches!(l.kind, Kind::Comment | Kind::Str)).map(|l| l.start..l.end).collect();
    let mut folds = bracket_folds(text, b'{', b'}', &skip);
    let lines = LineIndex::new(text);
    for b in &doc.blocks {
        let (s, e) = (lines.line(b.outer.start), lines.line(b.outer.end.saturating_sub(1)));
        if e > s {
            folds.push(Fold { start_line: s, end_line: e, kind: FoldKind::Region });
        }
    }
    // Multi-line comments.
    for l in doc.lexemes.iter().filter(|l| l.kind == Kind::Comment) {
        let (s, e) = (lines.line(l.start), lines.line(l.end.saturating_sub(1)));
        if e > s {
            folds.push(Fold { start_line: s, end_line: e, kind: FoldKind::Comment });
        }
    }
    // #if ... #endif
    let mut stack = Vec::new();
    for l in doc.lexemes.iter().filter(|l| l.kind == Kind::Directive) {
        match directive_name(l.text(text)) {
            "if" | "ifdef" | "ifndef" => stack.push(lines.line(l.start)),
            "endif" => {
                if let Some(s) = stack.pop() {
                    let e = lines.line(l.start);
                    if e > s {
                        folds.push(Fold { start_line: s, end_line: e, kind: FoldKind::Region });
                    }
                }
            }
            _ => {}
        }
    }
    // Runs of #include lines.
    let includes: Vec<u32> = doc
        .lexemes
        .iter()
        .filter(|l| l.kind == Kind::Directive && directive_name(l.text(text)).starts_with("include"))
        .map(|l| lines.line(l.start))
        .collect();
    let mut run_start = None;
    for (n, &line) in includes.iter().enumerate() {
        let start = *run_start.get_or_insert(line);
        let continues = includes.get(n + 1).is_some_and(|&next| next == line + 1);
        if !continues {
            if line > start {
                folds.push(Fold { start_line: start, end_line: line, kind: FoldKind::Imports });
            }
            run_start = None;
        }
    }
    folds
}

pub struct LineIndex {
    starts: Vec<usize>,
}

impl LineIndex {
    pub fn new(text: &str) -> Self {
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        LineIndex { starts }
    }

    pub fn line(&self, offset: usize) -> u32 {
        (self.starts.partition_point(|&s| s <= offset) - 1) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHADER: &str = r#"Shader "Custom/Test"
{
    Properties
    {
        [HDR] _BaseColor ("Base Color", Color) = (1,1,1,1)
        _BaseMap ("Base Map", 2D) = "white" {}
    }
    SubShader
    {
        Tags { "RenderType" = "Opaque" "RenderPipeline" = "UniversalPipeline" }
        Pass
        {
            Name "Forward"
            Tags { "LightMode" = "UniversalForward" }
            Cull Back
            HLSLPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"

            struct Attributes
            {
                float4 positionOS : POSITION;
                float2 uv : TEXCOORD0;
            };

            TEXTURE2D(_BaseMap);
            SAMPLER(sampler_BaseMap);

            CBUFFER_START(UnityPerMaterial)
                half4 _BaseColor;
                float4 _BaseMap_ST;
            CBUFFER_END

            float4 vert(Attributes input) : SV_POSITION
            {
                return TransformObjectToHClip(input.positionOS.xyz);
            }

            half4 frag() : SV_Target
            {
                return _BaseColor;
            }
            ENDHLSL
        }
    }
    Fallback Off
}
"#;

    #[test]
    fn finds_hlsl_block() {
        let doc = Doc::new(SHADER, Lang::ShaderLab);
        assert_eq!(doc.blocks.len(), 1);
        assert_eq!(doc.blocks[0].opener, "HLSLPROGRAM");
        assert!(doc.in_hlsl(SHADER.find("struct").unwrap()));
        assert!(!doc.in_hlsl(SHADER.find("Cull").unwrap()));
    }

    #[test]
    fn shaderlab_outline() {
        let doc = Doc::new(SHADER, Lang::ShaderLab);
        let decls = declarations(&doc);
        let names: Vec<(&str, DeclKind)> = decls.iter().map(|d| (d.name.as_str(), d.kind)).collect();
        assert_eq!(names[0], ("Custom/Test", DeclKind::Shader));
        assert!(names.contains(&("_BaseColor", DeclKind::Property)));
        assert!(names.contains(&("_BaseMap", DeclKind::Property)));
        let pass = decls.iter().find(|d| d.kind == DeclKind::Pass).unwrap();
        assert_eq!(pass.name, "Forward");
        assert_eq!(pass.detail.as_deref(), Some("UniversalForward"));
        for n in ["Attributes", "positionOS", "_BaseMap", "sampler_BaseMap", "UnityPerMaterial", "_BaseColor", "vert", "frag"] {
            assert!(decls.iter().any(|d| d.name == n), "{n} missing: {names:?}");
        }
        let vert = decls.iter().find(|d| d.name == "vert").unwrap();
        assert_eq!(vert.detail.as_deref(), Some("float4 vert(Attributes input)"));
        // Parents come before children.
        for (i, d) in decls.iter().enumerate() {
            if let Some(p) = d.parent {
                assert!(p < i);
            }
        }
        let block = decls.iter().position(|d| d.kind == DeclKind::Block).unwrap();
        assert_eq!(decls[block].parent, Some(decls.iter().position(|d| d.kind == DeclKind::Pass).unwrap()));
        assert_eq!(decls.iter().find(|d| d.name == "vert").unwrap().parent, Some(block));
    }

    #[test]
    fn highlights_both_languages() {
        let doc = Doc::new(SHADER, Lang::ShaderLab);
        let decls = declarations(&doc);
        let toks = highlights(&doc, &decls);
        let kind_of = |s: &str| {
            let at = SHADER.find(s).unwrap();
            toks.iter().find(|t| t.range.start == at).map(|t| t.kind)
        };
        assert_eq!(kind_of("Shader"), Some(Highlight::Keyword));
        assert_eq!(kind_of("Cull"), Some(Highlight::Keyword));
        assert_eq!(kind_of("Back"), Some(Highlight::Constant));
        assert_eq!(kind_of("HDR"), Some(Highlight::Attribute));
        assert_eq!(kind_of("2D"), Some(Highlight::Type));
        assert_eq!(kind_of("#pragma"), Some(Highlight::Macro));
        assert_eq!(kind_of("float4 positionOS"), Some(Highlight::Type));
        assert_eq!(kind_of("POSITION;"), Some(Highlight::Attribute));
        assert_eq!(kind_of("TransformObjectToHClip"), Some(Highlight::Builtin));
        assert_eq!(kind_of("vert(Attributes"), Some(Highlight::Function));
        assert_eq!(kind_of("Attributes input"), Some(Highlight::Type));
        // No overlaps.
        let mut sorted = toks.clone();
        sorted.sort_by_key(|t| t.range.start);
        for w in sorted.windows(2) {
            assert!(w[0].range.end <= w[1].range.start);
        }
    }

    #[test]
    fn folds_block_and_braces() {
        let doc = Doc::new(SHADER, Lang::ShaderLab);
        let folds = folding(&doc);
        let lines = LineIndex::new(SHADER);
        let start = lines.line(SHADER.find("HLSLPROGRAM").unwrap());
        assert!(folds.iter().any(|f| f.start_line == start));
        assert!(folds.iter().any(|f| f.start_line == 1));
    }

    #[test]
    fn hlsl_file() {
        let src = "#ifndef MY_INC\n#define MY_INC\n#define SCALE 2.0\nstatic const float k = 1;\nStructuredBuffer<float4> _Points;\ninline float3 Wave(float3 p, float t)\n{\n    return p * sin(t);\n}\n#endif\n";
        let doc = Doc::new(src, Lang::Hlsl);
        let decls = declarations(&doc);
        let names: Vec<_> = decls.iter().map(|d| (d.name.as_str(), d.kind)).collect();
        assert!(names.contains(&("MY_INC", DeclKind::Macro)));
        assert!(names.contains(&("SCALE", DeclKind::Macro)));
        assert!(names.contains(&("k", DeclKind::Variable)));
        assert!(names.contains(&("_Points", DeclKind::Variable)));
        assert!(names.contains(&("Wave", DeclKind::Function)));
        assert_eq!(decls.iter().find(|d| d.name == "SCALE").unwrap().detail.as_deref(), Some("2.0"));
        let folds = folding(&doc);
        assert!(folds.iter().any(|f| f.start_line == 0 && f.end_line == 9));
    }
}

#[cfg(test)]
mod real_file {
    use super::*;

    /// `SHADER_FILE=/path/x.hlsl cargo test real_file -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn highlight_real_file() {
        let path = std::env::var("SHADER_FILE").expect("SHADER_FILE");
        let text = std::fs::read_to_string(&path).unwrap();
        let lang = if path.ends_with(".shader") { Lang::ShaderLab } else { Lang::Hlsl };
        let t = std::time::Instant::now();
        let doc = Doc::new(&text, lang);
        let decls = declarations(&doc);
        let toks = highlights(&doc, &decls);
        let lines = LineIndex::new(&text);
        let last = toks.iter().map(|t| lines.line(t.range.start)).max().unwrap_or(0);
        println!("{} tokens in {:?}, last token on line {}, file has {} lines, {} decls", toks.len(), t.elapsed(), last + 1, text.lines().count(), decls.len());
        for t in toks.iter().filter(|t| (112..116).contains(&lines.line(t.range.start))) {
            println!("  line {} {:?} {:?}", lines.line(t.range.start) + 1, t.kind, &text[t.range.clone()]);
        }
    }
}
