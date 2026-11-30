//! ShaderLab string slots: `Tags { "Key" = "Value" ... }` (a key, or a value of
//! the key before `=`) and a texture property's default (`= "white" {}`).

use crate::analysis::Doc;
use crate::lexer::{Kind, Lexeme};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Key,
    /// A value of this key (unquoted).
    Value(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    pub slot: Slot,
    /// The block belongs to a `Pass` (else to a `SubShader`).
    pub in_pass: bool,
    /// What an accepted item replaces: the whole string the caret is in
    /// (quotes included), the word, or nothing at the caret.
    pub replace: Range<usize>,
    /// The string or word the caret is in, unquoted (`""` when none).
    pub typed: String,
    /// `=` already follows: a key needs no `= ""` after it.
    pub assigned: bool,
    /// Keys already set in this block, the one at the caret excluded.
    pub used: Vec<String>,
}

fn unquote(s: &str) -> &str {
    s.trim_end_matches('\n').trim_matches('"')
}

fn terminated(text: &str, l: &Lexeme) -> bool {
    let s = l.text(text);
    s.len() >= 2 && s.ends_with('"')
}

/// Whether the caret at `offset` is in `l` (typing it).
fn holds(text: &str, l: &Lexeme, offset: usize) -> bool {
    match l.kind {
        // After the closing quote is outside; an unterminated string runs to the line end.
        Kind::Str => l.start < offset && (offset < l.end || !terminated(text, l)),
        Kind::Ident | Kind::Number => l.start < offset && offset <= l.end,
        _ => false,
    }
}

/// What a completion replaces at the caret and what was typed there: the whole
/// string the caret is in (quotes included), the word, or nothing.
fn token_at(text: &str, current: Option<Lexeme>, offset: usize, word: Range<usize>) -> (Range<usize>, String) {
    match current {
        Some(l) if l.kind == Kind::Str => {
            let end = if terminated(text, &l) { l.end } else { word.end.max(offset) };
            (l.start..end, unquote(&text[l.start..end]).to_string())
        }
        Some(l) => (l.start..l.end, l.text(text).to_string()),
        None => (offset..offset, String::new()),
    }
}

/// The default value of a texture property: `_Map ("Map", 2D) = "|" {}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextureDefault {
    /// `2D`, `3D`, `Cube`, ...
    pub ty: String,
    pub replace: Range<usize>,
    pub typed: String,
    /// `{}` already follows the value.
    pub braces: bool,
}

pub fn texture_default(doc: &Doc, offset: usize, word: Range<usize>) -> Option<TextureDefault> {
    if doc.in_hlsl(offset) {
        return None;
    }
    let in_properties = crate::analysis::declarations(doc)
        .iter()
        .any(|d| d.kind == crate::analysis::DeclKind::PropertiesBlock && d.range.start < offset && offset < d.range.end);
    if !in_properties {
        return None;
    }
    let text = doc.text;
    let code = doc.shaderlab_code();
    let current = code.iter().position(|l| holds(text, l, offset));
    let upto = current.unwrap_or_else(|| code.partition_point(|l| l.end <= offset));
    let [.., ty, close, eq] = &code[..upto] else { return None };
    let ty = ty.text(text);
    if !close.is_punct(text, ")") || !eq.is_punct(text, "=") || !crate::data::TEXTURE_PROPERTY_TYPES.contains(&ty) {
        return None;
    }
    let (replace, typed) = token_at(text, current.map(|c| code[c]), offset, word);
    let next = current.map_or(upto, |c| c + 1);
    let braces = code.get(next).is_some_and(|l| l.is_punct(text, "{"));
    Some(TextureDefault { ty: ty.to_string(), replace, typed, braces })
}

/// The tags block around `offset`, if any. `word` is the identifier at the caret.
pub fn site(doc: &Doc, offset: usize, word: Range<usize>) -> Option<Site> {
    if doc.in_hlsl(offset) {
        return None;
    }
    let text = doc.text;
    let code = doc.shaderlab_code();
    let current = code.iter().position(|l| holds(text, l, offset));
    let upto = current.unwrap_or_else(|| code.partition_point(|l| l.end <= offset));

    // Open braces before the caret, each with the word before it.
    let mut stack: Vec<(&str, usize)> = Vec::new();
    for (i, l) in code[..upto].iter().enumerate() {
        if l.is_punct(text, "{") {
            let owner = i.checked_sub(1).map(|p| code[p]).filter(|p| p.kind == Kind::Ident).map_or("", |p| p.text(text));
            stack.push((owner, i));
        } else if l.is_punct(text, "}") {
            stack.pop();
        }
    }
    let &(owner, open) = stack.last()?;
    if owner != "Tags" {
        return None;
    }
    let in_pass = stack.iter().any(|(o, _)| *o == "Pass");

    let before = &code[open + 1..upto];
    let slot = match before {
        [.., key, eq] if eq.is_punct(text, "=") && key.kind == Kind::Str => Slot::Value(unquote(key.text(text)).to_string()),
        [.., eq] if eq.is_punct(text, "=") => Slot::Value(String::new()),
        _ => Slot::Key,
    };

    let (replace, typed) = token_at(text, current.map(|c| code[c]), offset, word);
    let next = current.map_or(upto, |c| c + 1);
    let assigned = code.get(next).is_some_and(|l| l.is_punct(text, "="));

    // Keys of the block: strings followed by `=`, up to its closing brace.
    let mut used = Vec::new();
    for (i, l) in code.iter().enumerate().skip(open + 1) {
        if l.is_punct(text, "}") || l.is_punct(text, "{") {
            break;
        }
        if l.kind == Kind::Str && Some(i) != current && code.get(i + 1).is_some_and(|n| n.is_punct(text, "=")) {
            used.push(unquote(l.text(text)).to_string());
        }
    }
    Some(Site { slot, in_pass, replace, typed, assigned, used })
}

/// The pipeline the shader declares with `"RenderPipeline" = "..."`: `URP` or `HDRP`.
pub fn pipeline(doc: &Doc) -> Option<&'static str> {
    let text = doc.text;
    let code = doc.shaderlab_code();
    code.windows(3).find_map(|w| {
        let [k, eq, v] = w else { return None };
        if k.kind != Kind::Str || unquote(k.text(text)) != "RenderPipeline" || !eq.is_punct(text, "=") || v.kind != Kind::Str {
            return None;
        }
        match unquote(v.text(text)) {
            "UniversalPipeline" => Some("URP"),
            "HDRenderPipeline" => Some("HDRP"),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::Lang;
    use crate::features::word_at;

    /// The site at `|` in `src` (the marker removed).
    fn at(src: &str) -> Option<Site> {
        let offset = src.find('|').unwrap();
        let text = src.replacen('|', "", 1);
        let doc = Doc::new(&text, Lang::ShaderLab);
        let (word, _) = word_at(&text, offset);
        site(&doc, offset, word)
    }

    const HEAD: &str = "Shader \"T\" { SubShader { ";

    #[test]
    fn key_and_value_slots() {
        let s = at(&format!("{HEAD}Tags {{ \"Ren|\" }} }} }}")).unwrap();
        assert_eq!(s.slot, Slot::Key);
        assert_eq!(s.typed, "Ren");
        assert!(!s.in_pass);
        assert!(!s.assigned);

        let src = format!("{HEAD}Tags {{ \"RenderType\" = \"Opa|\" }} }} }}");
        let s = at(&src).unwrap();
        assert_eq!(s.slot, Slot::Value("RenderType".into()));
        assert_eq!(s.typed, "Opa");
        let text = src.replacen('|', "", 1);
        assert_eq!(&text[s.replace.clone()], "\"Opa\"");

        // Unquoted word, and an empty block.
        let s = at(&format!("{HEAD}Tags {{ \"Queue\" = Tra| }} }} }}")).unwrap();
        assert_eq!(s.slot, Slot::Value("Queue".into()));
        assert_eq!(s.typed, "Tra");
        let s = at(&format!("{HEAD}Tags {{ | }} }} }}")).unwrap();
        assert_eq!(s.slot, Slot::Key);
        assert!(s.replace.is_empty());
    }

    #[test]
    fn next_key_used_keys_and_assignment() {
        let s = at(&format!("{HEAD}Tags {{ \"RenderType\" = \"Opaque\" \"|\" = \"X\" \"Queue\" = \"Geometry\" }} }} }}")).unwrap();
        assert_eq!(s.slot, Slot::Key);
        assert!(s.assigned);
        assert_eq!(s.used, ["RenderType", "Queue"]);
    }

    #[test]
    fn unterminated_string_stops_at_the_caret_word() {
        let src = format!("{HEAD}Tags {{ \"LightMode\" = \"Univ|\n }} }} }}");
        let s = at(&src).unwrap();
        assert_eq!(s.slot, Slot::Value("LightMode".into()));
        let text = src.replacen('|', "", 1);
        assert_eq!(&text[s.replace.clone()], "\"Univ");
    }

    #[test]
    fn pass_blocks_and_outside() {
        let s = at(&format!("{HEAD}Pass {{ Tags {{ \"|\" }} }} }} }}")).unwrap();
        assert!(s.in_pass);
        assert!(at(&format!("{HEAD}Pass {{ Cull |Back }} }} }}")).is_none());
        assert!(at(&format!("{HEAD}Tags {{ \"Queue\" = \"Geometry\" }} | }} }}")).is_none());
        // After the closing quote: the next key.
        let s = at(&format!("{HEAD}Tags {{ \"Queue\" = \"Geometry\"| }} }} }}")).unwrap();
        assert_eq!(s.slot, Slot::Key);
    }

    #[test]
    fn texture_defaults() {
        let at = |src: &str| {
            let offset = src.find('|').unwrap();
            let text = src.replacen('|', "", 1);
            let doc = Doc::new(&text, Lang::ShaderLab);
            let (word, _) = word_at(&text, offset);
            texture_default(&doc, offset, word)
        };
        let t = at("Shader \"T\" { Properties { _M (\"M\", 2D) = \"wh|\" {} } }").unwrap();
        assert_eq!((t.ty.as_str(), t.typed.as_str(), t.braces), ("2D", "wh", true));
        let t = at("Shader \"T\" { Properties { _M (\"M\", Cube) = | } }").unwrap();
        assert_eq!((t.ty.as_str(), t.braces), ("Cube", false));
        assert!(at("Shader \"T\" { Properties { _C (\"C\", Color) = \"|\" } }").is_none());
        assert!(at("Shader \"T\" { SubShader { Tags { \"Queue\" = \"|\" } } }").is_none());
    }

    #[test]
    fn declared_pipeline() {
        let doc = Doc::new("Shader \"T\" { SubShader { Tags { \"RenderPipeline\" = \"UniversalPipeline\" } } }", Lang::ShaderLab);
        assert_eq!(pipeline(&doc), Some("URP"));
        let doc = Doc::new("Shader \"T\" { SubShader { } }", Lang::ShaderLab);
        assert_eq!(pipeline(&doc), None);
    }
}
