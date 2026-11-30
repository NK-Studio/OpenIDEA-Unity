//! Completion, hover, declarations and include links.

use crate::analysis::{self, Decl, DeclKind, Doc};
use crate::data::{self, Entry};
use crate::includes::{self, ForeignDecl, Fs, Index};
use crate::tags::{self, Site, Slot};
use openidea_plugin::providers::{CompletionItem, CompletionKind};
use openidea_plugin::{Location, Position, Range, text};
use std::collections::HashSet;
use std::ops::Range as Span;

/// What a request needs besides the document: the project and file access.
pub struct Ctx<'a> {
    pub fs: &'a dyn Fs,
    /// The project root, `/`-separated; `None` without `project.read`.
    pub root: Option<String>,
    /// The document's absolute path, `/`-separated.
    pub path: String,
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The identifier around `offset`.
pub fn word_at(text: &str, offset: usize) -> (Span<usize>, &str) {
    let b = text.as_bytes();
    let offset = offset.min(b.len());
    let mut s = offset;
    while s > 0 && is_word(b[s - 1]) {
        s -= 1;
    }
    let mut e = offset;
    while e < b.len() && is_word(b[e]) {
        e += 1;
    }
    (s..e, &text[s..e])
}

fn to_range(text: &str, span: &Span<usize>) -> Range {
    Range { start: text::position(text, span.start), end: text::position(text, span.end) }
}

fn include_targets(doc: &Doc, idx: &mut Index, ctx: &Ctx) -> Vec<String> {
    includes::includes(doc)
        .iter()
        .filter_map(|i| idx.resolve(ctx.fs, ctx.root.as_deref(), &ctx.path, &i.raw))
        .collect()
}

fn markdown(signature: &str, doc: &str) -> String {
    format!("```hlsl\n{signature}\n```\n{doc}")
}

// --- completion ------------------------------------------------------------------

fn item(label: &str, kind: CompletionKind, detail: Option<&str>, doc: Option<&str>, sort: &str) -> CompletionItem {
    let mut it = CompletionItem::new(label, kind);
    it.detail = detail.map(str::to_string);
    it.documentation = doc.map(str::to_string);
    it.sort_text = Some(format!("{sort}{label}"));
    it
}

fn entry_items(out: &mut Vec<CompletionItem>, table: &[Entry], kind: CompletionKind, sort: &str) {
    for e in table {
        out.push(item(e.name, kind, Some(e.signature), Some(e.doc), sort));
    }
}

/// Whether `close` already ends a block opened at the caret: it comes after the
/// caret before any other `open`. Then completing `open` inserts it alone.
fn closer_follows(doc: &Doc, after: usize, pair: &data::BlockPair) -> bool {
    doc.lexemes
        .iter()
        .filter(|l| l.start >= after && l.kind == crate::lexer::Kind::Ident)
        .map(|l| l.text(doc.text))
        .find(|w| *w == pair.open || *w == pair.close)
        .is_some_and(|w| w == pair.close)
}

/// The openers of `pairs`: the whole block, or the opener alone when its closer follows.
fn block_items(out: &mut Vec<CompletionItem>, doc: &Doc, after: usize, pairs: &[data::BlockPair], doc_of: impl Fn(&str) -> Option<&'static str>, sort: &str) {
    for p in pairs {
        let mut it = item(p.open, CompletionKind::Snippet, Some(&p.display()), doc_of(p.open), sort);
        it.insert_text = if closer_follows(doc, after, p) { p.opener_snippet() } else { p.snippet() };
        it.snippet = true;
        out.push(it);
    }
}

fn decl_kind(kind: DeclKind) -> CompletionKind {
    match kind {
        DeclKind::Function => CompletionKind::Function,
        DeclKind::Struct => CompletionKind::Struct,
        DeclKind::Field => CompletionKind::Field,
        DeclKind::Macro => CompletionKind::Constant,
        DeclKind::Property => CompletionKind::Property,
        DeclKind::CBuffer => CompletionKind::Module,
        _ => CompletionKind::Variable,
    }
}

pub fn completion(doc: &Doc, at: Position, idx: &mut Index, ctx: &Ctx) -> Vec<CompletionItem> {
    let text = doc.text;
    let Some(offset) = text::offset(text, at) else { return Vec::new() };
    let line_start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let line = &text[line_start..offset];
    let (word_span, _) = word_at(text, offset);
    let before_word = text[..word_span.start].trim_end_matches([' ', '\t']);
    let trimmed = line.trim_start();
    let mut out = Vec::new();

    if doc.in_hlsl(offset) {
        // Preprocessor lines.
        if let Some(rest) = trimmed.strip_prefix('#') {
            let rest = rest.trim_start();
            if !rest.contains(char::is_whitespace) {
                for d in data::DIRECTIVES {
                    out.push(item(d, CompletionKind::Keyword, None, None, "0"));
                }
                return out;
            }
            if rest.starts_with("pragma") && rest.split_whitespace().count() <= 2 && !rest.ends_with(' ') || rest.trim_end() == "pragma" {
                entry_items(&mut out, data::PRAGMAS, CompletionKind::Keyword, "0");
                return out;
            }
            if rest.starts_with("include") {
                for p in data::COMMON_INCLUDES {
                    out.push(item(p, CompletionKind::File, None, None, "0"));
                }
                return out;
            }
        }
        // `: SEMANTIC`
        if before_word.ends_with(':') && !before_word.ends_with("::") {
            for s in data::SEMANTICS {
                out.push(item(s, CompletionKind::EnumMember, Some("semantic"), None, "0"));
            }
            return out;
        }
        let decls = analysis::declarations(doc);
        // `value.member`: struct fields, texture methods and swizzles.
        if before_word.ends_with('.') {
            let mut seen = HashSet::new();
            for d in decls.iter().filter(|d| d.kind == DeclKind::Field) {
                if seen.insert(d.name.clone()) {
                    out.push(item(&d.name, CompletionKind::Field, d.detail.as_deref(), None, "0"));
                }
            }
            for e in data::INTRINSICS.iter().filter(|e| e.signature.contains('.')) {
                out.push(item(e.name, CompletionKind::Method, Some(e.signature), Some(e.doc), "1"));
            }
            for s in ["xyz", "xy", "x", "y", "z", "w", "rgb", "rgba", "a"] {
                out.push(item(s, CompletionKind::Property, Some("swizzle"), None, "2"));
            }
            return out;
        }
        let mut seen: HashSet<String> = HashSet::new();
        for d in &decls {
            if d.kind.is_named_code() && d.kind != DeclKind::Field && seen.insert(d.name.clone()) {
                out.push(item(&d.name, decl_kind(d.kind), d.detail.as_deref(), None, "0"));
            }
        }
        let targets = include_targets(doc, idx, ctx);
        for d in idx.closure(ctx.fs, ctx.root.as_deref(), &targets) {
            if d.kind != DeclKind::Field && seen.insert(d.name.clone()) {
                let file = d.path.rsplit('/').next().unwrap_or_default();
                let detail = d.detail.clone().unwrap_or_default();
                out.push(item(&d.name, decl_kind(d.kind), Some(&format!("{detail}  ({file})")), None, "1"));
            }
        }
        let unity_doc = |name: &str| data::find(data::UNITY, name).map(|e| e.doc);
        block_items(&mut out, doc, word_span.end, data::HLSL_BLOCKS, unity_doc, "2");
        for p in data::HLSL_BLOCKS {
            seen.insert(p.open.to_string());
        }
        for e in data::UNITY {
            if seen.insert(e.name.to_string()) {
                // `CBUFFER_END`, `UNITY_MATRIX_M`: no parentheses added after them.
                let kind = if data::is_function_like(e) { CompletionKind::Function } else { CompletionKind::Constant };
                out.push(item(e.name, kind, Some(e.signature), Some(e.doc), "2"));
            }
        }
        for e in data::INTRINSICS.iter().filter(|e| !e.signature.contains('.')) {
            out.push(item(e.name, CompletionKind::Function, Some(e.signature), Some(e.doc), "2"));
        }
        for t in data::completion_types() {
            out.push(item(&t, CompletionKind::TypeParameter, Some("type"), None, "3"));
        }
        for k in data::HLSL_KEYWORDS {
            out.push(item(k, CompletionKind::Keyword, None, None, "4"));
        }
        return out;
    }

    // ShaderLab.
    if let Some(site) = tags::site(doc, offset, word_span.clone()) {
        return tag_items(doc, &site);
    }
    if let Some(t) = tags::texture_default(doc, offset, word_span.clone()) {
        return texture_items(doc, &t);
    }
    if before_word.ends_with('[') {
        for a in data::PROPERTY_ATTRIBUTES {
            out.push(item(a, CompletionKind::Property, Some("property attribute"), None, "0"));
        }
        return out;
    }
    let in_properties = analysis::declarations(doc)
        .iter()
        .any(|d| d.kind == DeclKind::PropertiesBlock && d.range.start < offset && offset < d.range.end);
    if in_properties {
        for t in data::PROPERTY_TYPES {
            out.push(item(t, CompletionKind::TypeParameter, Some("property type"), None, "0"));
        }
    }
    let shaderlab_doc = |name: &str| data::find(data::SHADERLAB_DOCS, name).map(|e| e.doc);
    block_items(&mut out, doc, word_span.end, data::SHADERLAB_BLOCKS, shaderlab_doc, "1");
    let is_block = |name: &str| data::SHADERLAB_BLOCKS.iter().any(|p| p.open == name);
    for e in data::SHADERLAB_DOCS.iter().filter(|e| !is_block(e.name)) {
        out.push(item(e.name, CompletionKind::Keyword, Some(e.signature), Some(e.doc), "1"));
    }
    for k in data::SHADERLAB_KEYWORDS.iter().chain(data::SHADERLAB_COMMANDS) {
        if data::find(data::SHADERLAB_DOCS, k).is_none() && !is_block(k) {
            out.push(item(k, CompletionKind::Keyword, None, None, "2"));
        }
    }
    for v in data::SHADERLAB_VALUES {
        out.push(item(v, CompletionKind::EnumMember, None, None, "3"));
    }
    // Property names, for `Cull [_Cull]` and the like.
    for d in analysis::declarations(doc).iter().filter(|d| d.kind == DeclKind::Property) {
        out.push(item(&d.name, CompletionKind::Property, d.detail.as_deref(), None, "4"));
    }
    out
}

fn tag_scope(scope: data::TagScope) -> &'static str {
    match scope {
        data::TagScope::SubShader => "SubShader tag",
        data::TagScope::Pass => "Pass tag",
        data::TagScope::Both => "SubShader / Pass tag",
    }
}

fn tag_doc(t: &data::TagDef) -> String {
    let values: Vec<String> = t.values.iter().map(|v| format!("`{}`", v.name)).collect();
    format!("{}\n\nValues: {}", t.doc, values.join(", "))
}

fn value_doc(key: &str, v: &Entry) -> String {
    let doc = match (key, v.signature) {
        ("Queue", n) => format!("Render queue {n}. {}", v.doc),
        (_, "") => v.doc.to_string(),
        (_, p) => format!("{} ({p})", v.doc),
    };
    format!("`\"{key}\" = \"{}\"`\n\n{doc}", v.name)
}

/// Keys of a `Tags` block (this block's scope first, keys already set left out),
/// or the values of the key before `=` (the shader's pipeline first).
fn tag_items(doc: &Doc, site: &Site) -> Vec<CompletionItem> {
    let replace = Some(to_range(doc.text, &site.replace));
    let mut out = Vec::new();
    match &site.slot {
        Slot::Key => {
            for (i, t) in data::TAGS.iter().enumerate() {
                if site.used.iter().any(|u| u == t.name) {
                    continue;
                }
                let rank = match (t.scope, site.in_pass) {
                    (data::TagScope::Pass, true) | (data::TagScope::SubShader, false) => 0,
                    (data::TagScope::Both, _) => 1,
                    _ => 2,
                };
                let mut it = item(t.name, CompletionKind::Property, Some(tag_scope(t.scope)), Some(&tag_doc(t)), "");
                it.sort_text = Some(format!("{rank}{i:03}"));
                it.replace = replace;
                if site.assigned {
                    it.insert_text = format!("\"{}\"", t.name);
                } else {
                    it.insert_text = format!("\"{}\" = \"$1\"", t.name);
                    it.snippet = true;
                }
                out.push(it);
            }
        }
        Slot::Value(key) => {
            let Some(t) = data::find_tag(key) else { return out };
            let active = tags::pipeline(doc);
            for (i, v) in t.values.iter().enumerate() {
                let rank = match active {
                    Some(p) if v.signature.contains(p) => 0,
                    Some(_) if ["URP", "Built-in", "HDRP"].iter().any(|p| v.signature.contains(p)) => 2,
                    _ => 1,
                };
                let detail = match (key.as_str(), v.signature) {
                    ("Queue", n) => Some(format!("= {n}")),
                    (_, "") => None,
                    (_, p) => Some(p.to_string()),
                };
                let mut it = item(v.name, CompletionKind::EnumMember, detail.as_deref(), Some(&value_doc(key, v)), "");
                it.sort_text = Some(format!("{rank}{i:03}"));
                it.replace = replace;
                it.insert_text = format!("\"{}\"", v.name);
                out.push(it);
            }
        }
    }
    out
}

fn texture_doc(t: &Entry) -> String {
    format!("`\"{}\"` \u{2014} built-in default texture ({})\n\n{}", t.name, t.signature, t.doc)
}

/// The built-in default textures for a `2D` property's value; `{}` added when missing.
/// Cube, 3D and array textures have no named defaults (Unity uses gray).
fn texture_items(doc: &Doc, t: &tags::TextureDefault) -> Vec<CompletionItem> {
    if t.ty != "2D" {
        return Vec::new();
    }
    let replace = Some(to_range(doc.text, &t.replace));
    data::DEFAULT_TEXTURES
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let mut it = item(e.name, CompletionKind::Value, Some(e.signature), Some(&texture_doc(e)), "");
            it.sort_text = Some(format!("{i:03}"));
            it.replace = replace;
            it.insert_text = if t.braces { format!("\"{}\"", e.name) } else { format!("\"{}\" {{}}", e.name) };
            it
        })
        .collect()
}

/// Hover on a key or value string of a `Tags` block.
fn tag_hover(doc: &Doc, offset: usize) -> Option<(String, Range)> {
    let site = tags::site(doc, offset, offset..offset)?;
    if doc.text.as_bytes().get(site.replace.start) != Some(&b'"') {
        return None;
    }
    let range = to_range(doc.text, &site.replace);
    match &site.slot {
        Slot::Key => {
            let t = data::find_tag(&site.typed)?;
            Some((format!("`\"{}\"` \u{2014} {}\n\n{}", t.name, tag_scope(t.scope), tag_doc(t)), range))
        }
        Slot::Value(key) => {
            let t = data::find_tag(key)?;
            // `"Geometry+1"`: the queue without its offset.
            let name = site.typed.split(['+', '-']).next().unwrap_or_default();
            let v = t.values.iter().find(|v| v.name == name)?;
            Some((value_doc(key, v), range))
        }
    }
}

// --- hover -----------------------------------------------------------------------

pub fn hover(doc: &Doc, at: Position, idx: &mut Index, ctx: &Ctx) -> Option<(String, Range)> {
    let text = doc.text;
    let offset = text::offset(text, at)?;
    let (span, word) = word_at(text, offset);
    if word.is_empty() {
        return None;
    }
    let range = to_range(text, &span);
    let line_start = text[..span.start].rfind('\n').map_or(0, |i| i + 1);
    let line = text[line_start..span.start].trim_start();

    if doc.in_hlsl(offset) {
        if line.starts_with('#') && line.trim_start_matches('#').trim_start().starts_with("pragma") {
            if let Some(e) = data::find(data::PRAGMAS, word) {
                return Some((markdown(e.signature, e.doc), range));
            }
        }
        let decls = analysis::declarations(doc);
        if let Some(d) = decls.iter().find(|d| d.name == word && d.kind.is_named_code() && d.name_range != span) {
            return Some((decl_markdown(d.kind, &d.name, d.detail.as_deref(), None), range));
        }
        if data::is_semantic(word) {
            return Some((format!("`{word}`: shader input / output semantic."), range));
        }
        let known = data::find(data::INTRINSICS, word).or_else(|| data::find(data::UNITY, word));
        let targets = include_targets(doc, idx, ctx);
        let foreign = idx.closure(ctx.fs, ctx.root.as_deref(), &targets).into_iter().find(|d| d.name == word);
        return match (known, foreign) {
            (Some(e), Some(d)) => Some((format!("{}\n\nDeclared in `{}` (line {})", markdown(e.signature, e.doc), short_path(&d.path), d.position.line + 1), range)),
            (Some(e), None) => Some((markdown(e.signature, e.doc), range)),
            (None, Some(d)) => Some((decl_markdown(d.kind, &d.name, d.detail.as_deref(), Some(&d)), range)),
            (None, None) => None,
        };
    }
    if let Some(found) = tag_hover(doc, offset) {
        return Some(found);
    }
    if let Some(t) = tags::texture_default(doc, offset, offset..offset)
        && doc.text.as_bytes().get(t.replace.start) == Some(&b'"')
        && let Some(e) = data::find(data::DEFAULT_TEXTURES, &t.typed)
    {
        return Some((texture_doc(e), to_range(text, &t.replace)));
    }
    if let Some(e) = data::find(data::SHADERLAB_DOCS, word) {
        return Some((markdown(e.signature, e.doc), range));
    }
    let decls = analysis::declarations(doc);
    decls
        .iter()
        .find(|d| d.name == word && d.kind == DeclKind::Property)
        .map(|d| (decl_markdown(d.kind, &d.name, d.detail.as_deref(), None), range))
}

fn decl_markdown(kind: DeclKind, name: &str, detail: Option<&str>, from: Option<&ForeignDecl>) -> String {
    let code = match (kind, detail) {
        (DeclKind::Function, Some(sig)) => sig.to_string(),
        (DeclKind::Macro, Some(v)) => format!("#define {name} {v}"),
        (DeclKind::Macro, None) => format!("#define {name}"),
        (DeclKind::Struct, _) => format!("struct {name}"),
        (DeclKind::CBuffer, _) => format!("cbuffer {name}"),
        (DeclKind::Property, Some(d)) => format!("{name} ({d})"),
        (_, Some(ty)) => format!("{ty} {name}"),
        (_, None) => name.to_string(),
    };
    let mut md = format!("```hlsl\n{code}\n```");
    if let Some(f) = from {
        md.push_str(&format!("\n\nDeclared in `{}` (line {})", short_path(&f.path), f.position.line + 1));
    }
    md
}

fn short_path(path: &str) -> &str {
    for marker in ["/Library/PackageCache/", "/Packages/", "/Assets/"] {
        if let Some(i) = path.find(marker) {
            return &path[i + 1..];
        }
    }
    path
}

// --- declarations and links --------------------------------------------------------

pub fn definition(doc: &Doc, at: Position, idx: &mut Index, ctx: &Ctx) -> Vec<Location> {
    let text = doc.text;
    let Some(offset) = text::offset(text, at) else { return Vec::new() };
    // On an include: the included file.
    for inc in includes::includes(doc) {
        if inc.range.start <= offset && offset <= inc.range.end {
            return idx
                .resolve(ctx.fs, ctx.root.as_deref(), &ctx.path, &inc.raw)
                .map(|p| vec![Location { path: p, range: Range::default() }])
                .unwrap_or_default();
        }
    }
    let (span, word) = word_at(text, offset);
    if word.is_empty() {
        return Vec::new();
    }
    let decls = analysis::declarations(doc);
    let local: Vec<&Decl> = decls
        .iter()
        .filter(|d| d.name == word && (d.kind.is_named_code() || d.kind == DeclKind::Property))
        .collect();
    // Already on the declaration itself: nothing to jump to locally.
    let on_decl = local.iter().any(|d| d.name_range == span);
    let mut out: Vec<Location> = local
        .iter()
        .filter(|d| d.name_range != span)
        .map(|d| Location { path: ctx.path.clone(), range: to_range(text, &d.name_range) })
        .collect();
    if out.is_empty() && !on_decl {
        let targets = include_targets(doc, idx, ctx);
        out.extend(
            idx.closure(ctx.fs, ctx.root.as_deref(), &targets)
                .into_iter()
                .filter(|d| d.name == word)
                .map(|d| Location { path: d.path.clone(), range: Range { start: d.position, end: d.end_position } }),
        );
    }
    out
}

pub fn document_links(doc: &Doc, idx: &mut Index, ctx: &Ctx) -> Vec<(Range, String)> {
    includes::includes(doc)
        .into_iter()
        .filter_map(|inc| {
            let target = idx.resolve(ctx.fs, ctx.root.as_deref(), &ctx.path, &inc.raw)?;
            // Link the path without its quotes.
            let span = inc.range.start + 1..inc.range.end.saturating_sub(1).max(inc.range.start + 1);
            Some((to_range(doc.text, &span), target))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::Lang;
    use crate::includes::tests::MemFs;

    const SRC: &str = "Shader \"T\" {\n Properties { _Tint (\"Tint\", Color) = (1,1,1,1) }\n SubShader { Pass {\n HLSLPROGRAM\n #pragma vertex vert\n #include \"Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl\"\n half4 _Tint;\n float4 vert(float4 p : POSITION) : SV_POSITION { return TransformObjectToHClip(p.xyz) * _Tint + GetCameraPositionWS().x; }\n ENDHLSL\n } }\n}\n";

    fn ctx(fs: &MemFs) -> Ctx<'_> {
        Ctx { fs, root: Some("/p".into()), path: "/p/Assets/T.shader".into() }
    }

    fn fs() -> MemFs {
        let mut f = MemFs::default();
        f.0.insert(
            "/p/Library/PackageCache/com.unity.render-pipelines.universal@1/ShaderLibrary/Core.hlsl".into(),
            "float3 GetCameraPositionWS()\n{\n    return 0;\n}\n".into(),
        );
        f.0.insert(
            "/p/Library/PackageManager/projectResolution.json".into(),
            r#"{"outputs":{"com.unity.render-pipelines.universal@17.0.4":{"name":"com.unity.render-pipelines.universal","resolvedPath":"/p/Library/PackageCache/com.unity.render-pipelines.universal@1"}}}"#.into(),
        );
        f
    }

    fn pos(s: &str) -> Position {
        text::position(SRC, SRC.find(s).unwrap())
    }

    #[test]
    fn hover_intrinsic_and_local() {
        let fs = fs();
        let doc = Doc::new(SRC, Lang::ShaderLab);
        let mut idx = Index::default();
        let (md, _) = hover(&doc, pos("TransformObjectToHClip"), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("float4 TransformObjectToHClip(float3 positionOS)"));
        let (md, _) = hover(&doc, pos("vertex vert"), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("#pragma vertex"));
        let (md, _) = hover(&doc, pos("GetCameraPositionWS"), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("float3 GetCameraPositionWS()"), "{md}");
        assert!(md.contains("Library/PackageCache/com.unity.render-pipelines.universal@1/ShaderLibrary/Core.hlsl"), "{md}");
        let (md, _) = hover(&doc, pos("Pass"), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("rendering of the object"));
    }

    #[test]
    fn definition_local_and_included() {
        let fs = fs();
        let doc = Doc::new(SRC, Lang::ShaderLab);
        let mut idx = Index::default();
        let use_of_tint = SRC.rfind("_Tint").unwrap();
        let locs = definition(&doc, text::position(SRC, use_of_tint), &mut idx, &ctx(&fs));
        assert_eq!(locs.len(), 2, "property and cbuffer variable: {locs:?}");
        let locs = definition(&doc, pos("GetCameraPositionWS"), &mut idx, &ctx(&fs));
        assert_eq!(locs.len(), 1);
        assert!(locs[0].path.ends_with("ShaderLibrary/Core.hlsl"));
        assert_eq!(locs[0].range.start.line, 0);
        let locs = definition(&doc, pos("Packages/com.unity"), &mut idx, &ctx(&fs));
        assert!(locs[0].path.ends_with("Core.hlsl"));
    }

    #[test]
    fn completion_contexts() {
        let fs = fs();
        let doc = Doc::new(SRC, Lang::ShaderLab);
        let mut idx = Index::default();
        let labels = |p: Position, idx: &mut Index| completion(&doc, p, idx, &ctx(&fs)).into_iter().map(|i| i.label).collect::<Vec<_>>();
        let in_hlsl = labels(pos("return"), &mut idx);
        for want in ["TransformObjectToHClip", "saturate", "float4", "vert", "_Tint", "GetCameraPositionWS"] {
            assert!(in_hlsl.iter().any(|l| l == want), "{want}");
        }
        let semantics = labels(pos("POSITION)"), &mut idx);
        assert!(semantics.iter().any(|l| l == "SV_Target"));
        let shaderlab = labels(pos("SubShader"), &mut idx);
        assert!(shaderlab.iter().any(|l| l == "ZWrite"));
        assert!(!shaderlab.iter().any(|l| l == "saturate"));
        let pragma = labels(pos("vertex vert"), &mut idx);
        assert!(pragma.iter().any(|l| l == "multi_compile_instancing"));
    }

    #[test]
    fn tag_completion_and_hover() {
        let fs = fs();
        let mut idx = Index::default();
        let src = "Shader \"T\" { SubShader {\n Tags { \"RenderPipeline\" = \"UniversalPipeline\" \"RenderType\" = \"Opa\" \"\" }\n Pass { Tags { \"LightMode\" = \"\" } }\n } }";
        let doc = Doc::new(src, Lang::ShaderLab);
        let complete = |at: usize, idx: &mut Index| completion(&doc, text::position(src, at), idx, &ctx(&fs));

        // A value: only that key's values, replacing the whole string.
        let opa = src.find("Opa").unwrap() + 3;
        let items = complete(opa, &mut idx);
        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        assert!(labels.contains(&"Opaque") && labels.contains(&"TransparentCutout"), "{labels:?}");
        assert!(!labels.contains(&"ZWrite"));
        let opaque = items.iter().find(|i| i.label == "Opaque").unwrap();
        assert_eq!(opaque.insert_text, "\"Opaque\"");
        let r = opaque.replace.unwrap();
        assert_eq!(&src[text::offset(src, r.start).unwrap()..text::offset(src, r.end).unwrap()], "\"Opa\"");

        // The next key: keys already set left out, SubShader tags first, `= ""` added.
        let key = src.find("\"\" }").unwrap() + 1;
        let items = complete(key, &mut idx);
        assert!(!items.iter().any(|i| i.label == "RenderType" || i.label == "RenderPipeline"));
        let queue = items.iter().find(|i| i.label == "Queue").unwrap();
        let light = items.iter().find(|i| i.label == "LightMode").unwrap();
        assert!(queue.sort_text < light.sort_text);
        assert!(queue.snippet);
        assert_eq!(queue.insert_text, "\"Queue\" = \"$1\"");

        // LightMode in a URP shader: URP passes first.
        let light = src.find("\"LightMode\" = \"").unwrap() + "\"LightMode\" = \"".len();
        let items = complete(light, &mut idx);
        let rank = |l: &str| items.iter().find(|i| i.label == l).unwrap().sort_text.clone();
        assert!(rank("UniversalForward") < rank("ForwardBase"));
        assert!(rank("ShadowCaster") < rank("ForwardBase"));
        assert!(items.iter().all(|i| i.kind == Some(CompletionKind::EnumMember)));

        // Hover on a key and on a value.
        let (md, _) = hover(&doc, text::position(src, src.find("RenderType").unwrap() + 2), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("SubShader tag") && md.contains("`TransparentCutout`"), "{md}");
        let (md, _) = hover(&doc, text::position(src, src.find("UniversalPipeline").unwrap() + 2), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("Universal Render Pipeline"), "{md}");
        let queued = "Shader \"T\" { SubShader { Tags { \"Queue\" = \"Geometry+1\" } } }";
        let qdoc = Doc::new(queued, Lang::ShaderLab);
        let (md, _) = hover(&qdoc, text::position(queued, queued.find("Geometry").unwrap() + 2), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("2000"), "{md}");
    }

    #[test]
    fn block_macros() {
        let fs = fs();
        let mut idx = Index::default();
        let src = "Shader \"T\" { SubShader { Pass {\n HLSLPROGRAM\n CBUF\n CBUFFER_START\n half4 _A;\n CBUFFER_END\n float4 m = UNITY_MATRIX_M;\n ENDHLSL\n HLSLPR\n } } }";
        let doc = Doc::new(src, Lang::ShaderLab);
        let complete = |at: usize, idx: &mut Index| completion(&doc, text::position(src, at), idx, &ctx(&fs));
        let find = |items: &[CompletionItem], l: &str| items.iter().find(|i| i.label == l).cloned().unwrap();

        // No CBUFFER_END before the next CBUFFER_START: the whole block.
        let items = complete(src.find("CBUF\n").unwrap() + 4, &mut idx);
        let cb = find(&items, "CBUFFER_START");
        assert!(cb.snippet);
        assert_eq!(cb.insert_text, "CBUFFER_START(${1:UnityPerMaterial})\n\t$0\nCBUFFER_END");
        assert_eq!(items.iter().filter(|i| i.label == "CBUFFER_START").count(), 1);
        let inst = find(&items, "UNITY_INSTANCING_BUFFER_START");
        assert_eq!(inst.insert_text, "UNITY_INSTANCING_BUFFER_START(${1:Props})\n\t$0\nUNITY_INSTANCING_BUFFER_END(${1:Props})");
        // Object-like macros are constants (no parentheses added), function-like ones functions.
        assert_eq!(find(&items, "CBUFFER_END").kind, Some(CompletionKind::Constant));
        assert_eq!(find(&items, "UNITY_MATRIX_M").kind, Some(CompletionKind::Constant));
        assert_eq!(find(&items, "TEXTURE2D").kind, Some(CompletionKind::Function));

        // Retyping an opener whose closer follows: the opener alone.
        let items = complete(src.find("CBUFFER_START\n").unwrap() + 13, &mut idx);
        assert_eq!(find(&items, "CBUFFER_START").insert_text, "CBUFFER_START(${1:UnityPerMaterial})");

        // ShaderLab: HLSLPROGRAM ... ENDHLSL.
        let items = complete(src.find("HLSLPR\n").unwrap() + 6, &mut idx);
        let hp = find(&items, "HLSLPROGRAM");
        assert_eq!(hp.insert_text, "HLSLPROGRAM\n\t$0\nENDHLSL");
        assert_eq!(items.iter().filter(|i| i.label == "HLSLPROGRAM").count(), 1);
    }

    #[test]
    fn texture_default_values() {
        let fs = fs();
        let mut idx = Index::default();
        let src = "Shader \"T\" { Properties {\n _BaseMap (\"Base\", 2D) = \"wh\" {}\n _BumpMap (\"Normal\", 2D) = bu\n _Cube (\"Cube\", Cube) = \"\" {}\n } }";
        let doc = Doc::new(src, Lang::ShaderLab);
        let complete = |at: usize, idx: &mut Index| completion(&doc, text::position(src, at), idx, &ctx(&fs));

        let items = complete(src.find("wh\"").unwrap() + 2, &mut idx);
        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["white", "black", "gray", "grey", "linearGray", "linearGrey", "bump", "red"]);
        let white = &items[0];
        assert_eq!(white.insert_text, "\"white\"");
        let r = white.replace.unwrap();
        assert_eq!(&src[text::offset(src, r.start).unwrap()..text::offset(src, r.end).unwrap()], "\"wh\"");

        // Unquoted, without `{}`: both added.
        let items = complete(src.find("bu\n").unwrap() + 2, &mut idx);
        assert_eq!(items.iter().find(|i| i.label == "bump").unwrap().insert_text, "\"bump\" {}");
        // A cubemap has no named defaults.
        assert!(complete(src.find("\"\" {}").unwrap() + 1, &mut idx).is_empty());

        let hovered = "Shader \"T\" { Properties { _M (\"M\", 2D) = \"bump\" {} } }";
        let hdoc = Doc::new(hovered, Lang::ShaderLab);
        let (md, _) = hover(&hdoc, text::position(hovered, hovered.find("bump").unwrap() + 1), &mut idx, &ctx(&fs)).unwrap();
        assert!(md.contains("flat normal map"), "{md}");
    }

    #[test]
    fn links() {
        let fs = fs();
        let doc = Doc::new(SRC, Lang::ShaderLab);
        let mut idx = Index::default();
        let links = document_links(&doc, &mut idx, &ctx(&fs));
        assert_eq!(links.len(), 1);
        assert!(links[0].1.ends_with("ShaderLibrary/Core.hlsl"));
    }
}
