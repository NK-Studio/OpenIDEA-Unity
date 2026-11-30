//! C#: what fits where a delegate is expected.
//!
//! `renderer.RegisterUIReloadCallback(|)` and `button.clicked += |` want a
//! delegate, but the C# language server does not tell plugins which. The Unity
//! package writes `Library/OpenIDEA/delegates.json` (every method and event of
//! Unity's and the project's assemblies that takes a delegate, with its
//! parameters); by the method or event name at the caret this offers a lambda,
//! the class's methods that take as many parameters, and a new method.

use crate::csharp::{Tok, class_header, is_word, start, tokens};
use openidea_plugin::providers::{CompletionItem, CompletionKind};
use openidea_plugin::{Range, TextEdit, text};
use std::collections::HashMap;

/// The project-relative path of the index the Unity package writes.
pub const INDEX_PATH: &str = "Library/OpenIDEA/delegates.json";

/// A delegate a method takes at argument `index` (or an event's handler).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub index: usize,
    /// `UIReloadCallback`, `Action<T>`.
    pub delegate: String,
    pub returns: String,
    /// The method's own type parameters (`RegisterCallback<TEventType>`).
    pub generics: Vec<String>,
    /// (type, name) of the delegate's parameters.
    pub params: Vec<(String, String)>,
}

#[derive(Debug, Default)]
pub struct Index {
    methods: HashMap<String, Vec<Signature>>,
    events: HashMap<String, Vec<Signature>>,
}

impl Index {
    pub fn parse(json: &str) -> Option<Index> {
        let v: serde_json::Value = serde_json::from_str(json).ok()?;
        let table = |key: &str| -> HashMap<String, Vec<Signature>> {
            let Some(obj) = v.get(key).and_then(|m| m.as_object()) else { return HashMap::new() };
            obj.iter()
                .map(|(name, list)| {
                    let sigs = list.as_array().into_iter().flatten().filter_map(signature).collect();
                    (name.clone(), sigs)
                })
                .collect()
        };
        Some(Index { methods: table("methods"), events: table("events") })
    }
}

fn signature(v: &serde_json::Value) -> Option<Signature> {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    Some(Signature {
        index: v.get("i")?.as_u64()? as usize,
        delegate: s("t")?,
        returns: s("r")?,
        generics: v.get("g").and_then(|g| g.as_array()).into_iter().flatten().filter_map(|g| g.as_str().map(str::to_string)).collect(),
        params: v
            .get("p")?
            .as_array()?
            .iter()
            .filter_map(|p| Some((p.get(0)?.as_str()?.to_string(), p.get(1)?.as_str()?.to_string())))
            .collect(),
    })
}

/// Where a delegate is expected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Site {
    /// Argument `index` of a call to `method`, with the type arguments written (`RegisterCallback<ClickEvent>(`).
    Call { method: String, type_args: Vec<String>, index: usize },
    /// After `name +=`.
    Event { name: String },
}

const NOT_CALLS: &[&str] = &[
    "if", "while", "for", "foreach", "switch", "catch", "using", "lock", "nameof", "typeof", "sizeof", "default", "return",
    "fixed", "checked", "unchecked", "when",
];

fn punct(t: &Tok, c: u8) -> bool {
    matches!(t, Tok::Punct(p, _) if *p == c)
}

fn word<'a>(text: &'a str, t: &Tok) -> Option<&'a str> {
    if let Tok::Word(r) = t { Some(&text[r.clone()]) } else { None }
}

/// The delegate slot the caret's word (starting at `word_start`) begins, if any.
pub fn site(text: &str, word_start: usize) -> Option<Site> {
    let toks = tokens(text);
    let before = toks.iter().position(|t| start(t) >= word_start).unwrap_or(toks.len());
    let toks = &toks[..before];
    // `name +=` / `name -=`
    if let [.., name, op, eq] = toks
        && punct(eq, b'=')
        && (punct(op, b'+') || punct(op, b'-'))
        && start(eq) == start(op) + 1
        && let Some(name) = word(text, name)
    {
        return Some(Site::Event { name: name.to_string() });
    }
    // The innermost open bracket, and the commas inside it.
    let mut stack: Vec<(u8, usize, usize)> = Vec::new(); // (bracket, token index, commas)
    for (i, t) in toks.iter().enumerate() {
        match t {
            Tok::Punct(c @ (b'(' | b'[' | b'{'), _) => stack.push((*c, i, 0)),
            Tok::Punct(b')' | b']' | b'}', _) => {
                stack.pop();
            }
            Tok::Punct(b',', _) => {
                if let Some(top) = stack.last_mut() {
                    top.2 += 1;
                }
            }
            _ => {}
        }
    }
    let &(bracket, open, commas) = stack.last()?;
    if bracket != b'(' {
        return None;
    }
    // Only at the start of an argument.
    let last = toks.last()?;
    if !(punct(last, b'(') || punct(last, b',')) {
        return None;
    }
    // `Name(` or `Name<T, U>(`
    let mut j = open.checked_sub(1)?;
    let mut type_args = Vec::new();
    if punct(&toks[j], b'>') {
        let mut depth = 0;
        let close = j;
        loop {
            if punct(&toks[j], b'>') {
                depth += 1;
            } else if punct(&toks[j], b'<') {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            j = j.checked_sub(1)?;
        }
        let inner = &text[start(&toks[j]) + 1..start(&toks[close])];
        type_args = split_top_level(inner);
        j = j.checked_sub(1)?;
    }
    let method = word(text, &toks[j])?;
    if NOT_CALLS.contains(&method) || method.as_bytes()[0].is_ascii_digit() {
        return None;
    }
    // A declaration (`void OnUIReload(`) is not a call.
    if j > 0 && let Some(prev) = word(text, &toks[j - 1]) && !matches!(prev, "return" | "await" | "new" | "in" | "out" | "ref") {
        return None;
    }
    Some(Site::Call { method: method.to_string(), type_args, index: commas })
}

fn split_top_level(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// Replaces whole identifiers `from[i]` by `to[i]` in `s`.
fn substitute(s: &str, from: &[String], to: &[String]) -> String {
    let mut out = String::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if is_word(b[i]) {
            let st = i;
            while i < b.len() && is_word(b[i]) {
                i += 1;
            }
            let w = &s[st..i];
            match from.iter().position(|f| f == w) {
                Some(k) => out.push_str(&to[k]),
                None => out.push_str(w),
            }
        } else {
            out.push(b[i] as char);
            i += 1;
        }
    }
    out
}

/// The signatures that fit `site`, type arguments filled in, one per parameter list.
pub fn candidates(index: &Index, site: &Site) -> Vec<Signature> {
    let (list, at, args) = match site {
        Site::Call { method, type_args, index: at } => (index.methods.get(method), Some(*at), type_args.as_slice()),
        Site::Event { name } => (index.events.get(name), None, &[][..]),
    };
    let mut out: Vec<Signature> = Vec::new();
    for sig in list.into_iter().flatten() {
        if at.is_some_and(|a| a != sig.index) {
            continue;
        }
        let mut sig = sig.clone();
        if !args.is_empty() && args.len() == sig.generics.len() {
            let g = sig.generics.clone();
            sig.delegate = substitute(&sig.delegate, &g, args);
            sig.returns = substitute(&sig.returns, &g, args);
            for p in &mut sig.params {
                p.0 = substitute(&p.0, &g, args);
            }
            sig.generics.clear();
        }
        if !out.iter().any(|o| o.params == sig.params && o.returns == sig.returns) {
            out.push(sig);
        }
    }
    out
}

/// A type parameter left in a signature (`T`, `TEventType`, `T0`): no method can be written for it.
fn unresolved(sig: &Signature, ty: &str) -> bool {
    let b = ty.as_bytes();
    sig.generics.iter().any(|g| g == ty)
        || (b.first() == Some(&b'T')
            && !ty.contains('_')
            && (b.len() == 1 || b[1].is_ascii_digit() || (b[1].is_ascii_uppercase() && ty.len() > 2 && ty[1..].bytes().any(|c| c.is_ascii_lowercase()))))
}

// --- the enclosing class --------------------------------------------------------------

struct Class {
    /// Token indexes of its `{` and `}` (`None` while unclosed).
    close: Option<usize>,
    /// Methods it declares: name and parameter count.
    methods: Vec<(String, usize)>,
}

fn enclosing_class(text: &str, toks: &[Tok], offset: usize) -> Option<Class> {
    let before = toks.iter().position(|t| start(t) >= offset).unwrap_or(toks.len());
    let mut stack: Vec<(bool, usize)> = Vec::new();
    let mut boundary = 0;
    for (i, t) in toks[..before].iter().enumerate() {
        match t {
            Tok::Punct(b'{', _) => {
                stack.push((class_header(text, &toks[boundary..i]).is_some(), i));
                boundary = i + 1;
            }
            Tok::Punct(b'}', _) => {
                stack.pop();
                boundary = i + 1;
            }
            Tok::Punct(b';' | b']', _) => boundary = i + 1,
            _ => {}
        }
    }
    let &(_, open) = stack.iter().rev().find(|(is_class, _)| *is_class)?;
    let mut methods = Vec::new();
    let mut depth = 0usize;
    let mut close = None;
    let mut i = open + 1;
    while i < toks.len() {
        match &toks[i] {
            Tok::Punct(b'{', _) => depth += 1,
            Tok::Punct(b'}', _) => {
                if depth == 0 {
                    close = Some(i);
                    break;
                }
                depth -= 1;
            }
            Tok::Punct(b'(', _) if depth == 0 => {
                if let Some(name) = word(text, &toks[i - 1])
                    && i >= 2
                    && word(text, &toks[i - 2]).is_some()
                {
                    // Count the parameters up to the matching `)`.
                    let (mut d, mut commas, mut any) = (0usize, 0usize, false);
                    let mut k = i + 1;
                    while k < toks.len() {
                        match &toks[k] {
                            Tok::Punct(b'(' | b'<' | b'[', _) => d += 1,
                            Tok::Punct(b')', _) if d == 0 => break,
                            Tok::Punct(b')' | b'>' | b']', _) => d = d.saturating_sub(1),
                            Tok::Punct(b',', _) if d == 0 => commas += 1,
                            _ => {}
                        }
                        any = true;
                        k += 1;
                    }
                    methods.push((name.to_string(), if any { commas + 1 } else { 0 }));
                    i = k;
                }
            }
            _ => {}
        }
        i += 1;
    }
    Some(Class { close, methods })
}

// --- completion ------------------------------------------------------------------------

fn lambda(sig: &Signature) -> (String, String) {
    let names: Vec<&str> = sig.params.iter().map(|p| p.1.as_str()).collect();
    let label = match names.as_slice() {
        [one] => format!("{one} =>"),
        _ => format!("({}) =>", names.join(", ")),
    };
    let fields: Vec<String> = names.iter().enumerate().map(|(i, n)| format!("${{{}:{n}}}", i + 1)).collect();
    let head = match fields.as_slice() {
        [one] => one.clone(),
        _ => format!("({})", fields.join(", ")),
    };
    let body = if sig.returns == "void" { "{ $0 }" } else { "$0" };
    let label = if sig.returns == "void" { format!("{label} {{ }}") } else { label };
    (label, format!("{head} => {body}"))
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// `OnUIReload` for `RegisterUIReloadCallback(UIReloadCallback)`, `OnClick` for
/// `RegisterCallback<ClickEvent>`, `OnClicked` for `clicked +=`.
fn method_name(site: &Site, sig: &Signature) -> String {
    let generic_delegates = ["Action", "UnityAction", "Func", "EventCallback", "EventHandler", "Predicate", "Converter", "Comparison"];
    let bare = sig.delegate.split('<').next().unwrap_or_default();
    let base = match site {
        Site::Call { type_args, .. } if !type_args.is_empty() => {
            let a = type_args[0].split('<').next().unwrap_or_default();
            a.strip_suffix("Event").filter(|s| !s.is_empty()).unwrap_or(a).to_string()
        }
        _ if !generic_delegates.contains(&bare) => {
            let mut b = bare;
            for suffix in ["Callback", "Handler", "Delegate"] {
                b = b.strip_suffix(suffix).filter(|s| !s.is_empty()).unwrap_or(b);
            }
            b.to_string()
        }
        Site::Call { method, .. } => {
            let mut b = method.as_str();
            for prefix in ["Register", "Add", "Set", "Subscribe", "On"] {
                b = b.strip_prefix(prefix).filter(|s| !s.is_empty()).unwrap_or(b);
            }
            for suffix in ["Callback", "Listener", "Handler"] {
                b = b.strip_suffix(suffix).filter(|s| !s.is_empty()).unwrap_or(b);
            }
            b.to_string()
        }
        Site::Event { name } => name.clone(),
    };
    format!("On{}", upper_first(&base))
}

fn indent_of_line(text: &str, offset: usize) -> &str {
    let line_start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let line = &text[line_start..];
    &line[..line.len() - line.trim_start().len()]
}

/// Lambdas, methods of the class and a new method for the delegate slot at the caret.
pub fn completion(text: &str, word_start: usize, index: &Index) -> Vec<CompletionItem> {
    let Some(site) = site(text, word_start) else { return Vec::new() };
    let sigs = candidates(index, &site);
    if sigs.is_empty() {
        return Vec::new();
    }
    let toks = tokens(text);
    let class = enclosing_class(text, &toks, word_start);
    let mut out = Vec::new();
    for (i, sig) in sigs.iter().enumerate() {
        let (label, insert) = lambda(sig);
        let mut it = CompletionItem::new(&label, CompletionKind::Snippet);
        it.detail = Some(sig.delegate.clone());
        it.documentation = Some(format!(
            "```csharp\n{} {}({})\n```\nA lambda for the `{}` this argument takes.",
            sig.returns,
            sig.delegate,
            sig.params.iter().map(|p| format!("{} {}", p.0, p.1)).collect::<Vec<_>>().join(", "),
            sig.delegate
        ));
        it.insert_text = insert;
        it.snippet = true;
        it.sort_text = Some(format!("!0{i:02}"));
        // Typing a parameter name or `(` still finds it.
        it.filter_text = Some(sig.params.first().map_or_else(|| "()".to_string(), |p| p.1.clone()));
        out.push(it);
    }
    let Some(class) = class else { return out };
    // The class's methods taking as many parameters.
    let counts: Vec<usize> = sigs.iter().map(|s| s.params.len()).collect();
    for (name, n) in &class.methods {
        if counts.contains(n) {
            let mut it = CompletionItem::new(name, CompletionKind::Method);
            it.detail = Some(format!("method group ({n} parameters)"));
            // A snippet: the editor adds `()` after a plain method item, and a method group has none.
            it.insert_text = name.clone();
            it.snippet = true;
            it.sort_text = Some(format!("!1{name}"));
            out.push(it);
        }
    }
    // A new method of the class, written before its closing brace.
    if let Some(close) = class.close {
        for (i, sig) in sigs.iter().enumerate() {
            if sig.params.iter().any(|p| unresolved(sig, &p.0)) || unresolved(sig, &sig.returns) {
                continue;
            }
            let mut name = method_name(&site, sig);
            let base = name.clone();
            let mut n = 2;
            while class.methods.iter().any(|(m, _)| *m == name) {
                name = format!("{base}{n}");
                n += 1;
            }
            let close_at = start(&toks[close]);
            let outer = indent_of_line(text, close_at).to_string();
            let unit = if outer.contains('\t') { "\t" } else { "    " };
            let inner = format!("{outer}{unit}");
            let params = sig.params.iter().map(|p| format!("{} {}", p.0, p.1)).collect::<Vec<_>>().join(", ");
            let body = if sig.returns == "void" { String::new() } else { format!("{inner}{unit}return default;\n") };
            // After the last line of the class body, before the line with `}`.
            let line_start = text[..close_at].rfind('\n').map_or(close_at, |p| p + 1);
            let stub = format!("\n{inner}{} {name}({params})\n{inner}{{\n{body}{inner}}}\n", sig.returns);
            let at = text::position(text, line_start);
            let mut it = CompletionItem::new(&format!("{name}  (new method)"), CompletionKind::Method);
            it.detail = Some(format!("{} {name}({params})", sig.returns));
            it.documentation = Some(format!("Adds `{} {name}({params})` to the class and passes it.", sig.returns));
            it.insert_text = name.clone();
            it.snippet = true;
            it.filter_text = Some(name.clone());
            it.sort_text = Some(format!("!2{i:02}"));
            it.additional_edits = vec![TextEdit { range: Range { start: at, end: at }, text: stub }];
            out.push(it);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX: &str = r#"{"stamp":"x","version":1,"methods":{
        "RegisterUIReloadCallback":[{"i":0,"t":"UIReloadCallback","r":"void","g":[],"p":[["PanelRenderer","renderer"],["VisualElement","root"]]}],
        "RegisterCallback":[{"i":0,"t":"EventCallback<TEventType>","r":"void","g":["TEventType"],"p":[["TEventType","evt"]]}],
        "AddListener":[{"i":0,"t":"UnityAction","r":"void","g":[],"p":[]}],
        "Where":[{"i":0,"t":"Func<TSource, bool>","r":"bool","g":["TSource"],"p":[["TSource","arg"]]}]},
        "events":{"clicked":[{"i":0,"t":"Action","r":"void","g":[],"p":[]}]}}"#;

    fn at(src: &str) -> (String, usize, usize) {
        let offset = src.find('|').unwrap();
        let text = src.replacen('|', "", 1);
        let b = text.as_bytes();
        let mut s = offset;
        while s > 0 && is_word(b[s - 1]) {
            s -= 1;
        }
        (text, offset, s)
    }

    const CLASS: &str = "public class TestCode : MonoBehaviour\n{\n    public PanelRenderer renderer;\n\n    void Start()\n    {\n        BODY\n    }\n\n    void Reload(PanelRenderer r, VisualElement v) { }\n}\n";

    #[test]
    fn sites() {
        let s = |body: &str| {
            let (text, _, ws) = at(&CLASS.replace("BODY", body));
            site(&text, ws)
        };
        assert_eq!(s("renderer.RegisterUIReloadCallback(|);"), Some(Site::Call { method: "RegisterUIReloadCallback".into(), type_args: vec![], index: 0 }));
        assert_eq!(s("root.RegisterCallback<ClickEvent>(On|);"), Some(Site::Call { method: "RegisterCallback".into(), type_args: vec!["ClickEvent".into()], index: 0 }));
        assert_eq!(s("Foo(a, |"), Some(Site::Call { method: "Foo".into(), type_args: vec![], index: 1 }));
        assert_eq!(s("button.clicked += |"), Some(Site::Event { name: "clicked".into() }));
        assert_eq!(s("if (|"), None);
        assert_eq!(s("Foo(a.|"), None);
        assert_eq!(s("Foo(x => { |"), None);
    }

    #[test]
    fn items_for_a_unity_callback() {
        let index = Index::parse(INDEX).unwrap();
        let (text, _, ws) = at(&CLASS.replace("BODY", "renderer.RegisterUIReloadCallback(|);"));
        let items = completion(&text, ws, &index);
        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["(renderer, root) => { }", "Reload", "OnUIReload  (new method)"]);
        assert_eq!(items[0].insert_text, "(${1:renderer}, ${2:root}) => { $0 }");
        let new = &items[2];
        assert_eq!(new.insert_text, "OnUIReload");
        assert!(new.snippet && items[1].snippet, "no `()` added after a method group");
        assert_eq!(new.additional_edits[0].text, "\n    void OnUIReload(PanelRenderer renderer, VisualElement root)\n    {\n    }\n");
        assert_eq!(new.additional_edits[0].range.start.line, text[..text.rfind('}').unwrap()].matches('\n').count() as u32);
    }

    #[test]
    fn generic_events_and_funcs() {
        let index = Index::parse(INDEX).unwrap();
        let get = |body: &str| {
            let (text, _, ws) = at(&CLASS.replace("BODY", body));
            completion(&text, ws, &index)
        };
        let items = get("root.RegisterCallback<ClickEvent>(|);");
        assert_eq!(items[0].label, "evt => { }");
        assert_eq!(items[0].detail.as_deref(), Some("EventCallback<ClickEvent>"));
        assert!(items.iter().any(|i| i.label == "OnClick  (new method)" && i.additional_edits[0].text.contains("void OnClick(ClickEvent evt)")));
        let items = get("button.clicked += |");
        assert_eq!(items[0].label, "() => { }");
        assert!(items.iter().any(|i| i.label == "OnClicked  (new method)"));
        // Unresolved type parameters: a lambda, no new method.
        let items = get("list.Where(|);");
        assert_eq!(items.iter().map(|i| i.label.as_str()).collect::<Vec<_>>(), ["arg =>"]);
        assert_eq!(items[0].insert_text, "${1:arg} => $0");
        assert!(get("Unknown(|);").is_empty());
    }
}
