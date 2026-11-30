//! Completion, hover, declarations and include links.

use crate::analysis::{self, Decl, DeclKind, Doc};
use crate::data::{self, Entry};
use crate::includes::{self, ForeignDecl, Fs, Index};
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
        for e in data::UNITY {
            if seen.insert(e.name.to_string()) {
                out.push(item(e.name, CompletionKind::Function, Some(e.signature), Some(e.doc), "2"));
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
    for e in data::SHADERLAB_DOCS {
        out.push(item(e.name, CompletionKind::Keyword, Some(e.signature), Some(e.doc), "1"));
    }
    for k in data::SHADERLAB_KEYWORDS.iter().chain(data::SHADERLAB_COMMANDS) {
        if data::find(data::SHADERLAB_DOCS, k).is_none() {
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
    fn links() {
        let fs = fs();
        let doc = Doc::new(SRC, Lang::ShaderLab);
        let mut idx = Index::default();
        let links = document_links(&doc, &mut idx, &ctx(&fs));
        assert_eq!(links.len(), 1);
        assert!(links[0].1.ends_with("ShaderLibrary/Core.hlsl"));
    }
}
