//! `#include` resolution and the declarations of included files.
//!
//! Unity resolves `#include "Packages/<name>/..."` through the package manager:
//! an embedded package lives in `<project>/Packages/<name>`, a registry or git
//! package in `<project>/Library/PackageCache/<name>@<hash>`, and a local
//! package wherever `Packages/manifest.json` points (`file:...`). Other paths
//! are relative to the including file or to the project root (`Assets/...`).

use crate::analysis::{self, Decl, DeclKind, Doc, Lang};
use crate::lexer::{Kind, directive_name};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Range;

/// File access, so the logic can be tested without the IDE.
pub trait Fs {
    fn read(&self, path: &str) -> Option<String>;
    fn is_file(&self, path: &str) -> bool;
    fn is_dir(&self, path: &str) -> bool;
}

/// An `#include` of a document: the path as written and the range of the string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Include {
    pub raw: String,
    pub range: Range<usize>,
}

pub fn includes(doc: &Doc) -> Vec<Include> {
    let text = doc.text;
    let lex = &doc.lexemes;
    let mut out = Vec::new();
    for (k, l) in lex.iter().enumerate() {
        if l.kind == Kind::Directive
            && matches!(directive_name(l.text(text)), "include" | "include_with_pragmas")
            && let Some(s) = lex.get(k + 1).filter(|s| s.kind == Kind::Str && s.in_directive)
        {
            let raw = s.text(text);
            let inner = raw.trim_start_matches(['"', '<']).trim_end_matches(['"', '>']);
            if !inner.is_empty() {
                out.push(Include { raw: inner.to_string(), range: s.start..s.end });
            }
        }
    }
    out
}

/// A declaration found in an included file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForeignDecl {
    pub name: String,
    pub kind: DeclKind,
    pub detail: Option<String>,
    pub path: String,
    pub name_range: Range<usize>,
    /// The included file's text is needed to turn byte offsets into positions.
    pub position: openidea_plugin::Position,
    pub end_position: openidea_plugin::Position,
}

struct Parsed {
    decls: Vec<ForeignDecl>,
    includes: Vec<String>,
}

/// Resolution and parse results, kept for the life of the plugin instance.
#[derive(Default)]
pub struct Index {
    files: HashMap<String, Option<Parsed>>,
    /// Package name → directory, per project root.
    packages: HashMap<String, HashMap<String, String>>,
}

/// Time spent reading new files per request, so one request stays within the
/// editor's 50 ms budget; the next request goes on where this one stopped.
pub const NEW_FILES_BUDGET: std::time::Duration = std::time::Duration::from_millis(25);
const MAX_FILES: usize = 600;

/// Joins `/`-separated paths and normalises `.` and `..` (`dir` may be `/a/b` or `C:/a/b`).
pub fn join(dir: &str, rel: &str) -> String {
    let base = if rel.starts_with('/') { "" } else { dir };
    let absolute = base.starts_with('/') || rel.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for p in base.split('/').chain(rel.split('/')) {
        match p {
            "" | "." => {}
            ".." => {
                // Never climb above a drive (`C:`).
                if parts.last().is_some_and(|l| !l.ends_with(':')) {
                    parts.pop();
                }
            }
            p => parts.push(p),
        }
    }
    let joined = parts.join("/");
    if absolute { format!("/{joined}") } else { joined }
}

fn parent_dir(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

impl Index {
    /// The directory of a package, by name.
    fn package_dir(&mut self, fs: &dyn Fs, root: &str, package: &str) -> Option<String> {
        if let Some(map) = self.packages.get(root) {
            return map.get(package).cloned();
        }
        let map = Self::read_package_dirs(fs, root);
        let dir = map.get(package).cloned();
        // Before Unity has resolved the project there is nothing to keep: try again later.
        if !map.is_empty() {
            self.packages.insert(root.to_string(), map);
        }
        dir
    }

    fn read_package_dirs(fs: &dyn Fs, root: &str) -> HashMap<String, String> {
        {
            let mut map = HashMap::new();
            // Local packages: "name": "file:<path>" in the manifest.
            if let Some(manifest) = fs.read(&format!("{root}/Packages/manifest.json")) {
                for (name, path) in local_packages(&manifest) {
                    let dir = join(&format!("{root}/Packages"), &path);
                    if !dir.ends_with(".tgz") {
                        map.insert(name, dir);
                    }
                }
            }
            // Where Unity's package manager put every package (registry and git
            // packages in Library/PackageCache/<name>@<hash>, tarballs, ...).
            let resolution = fs.read(&format!("{root}/Library/PackageManager/projectResolution.json"));
            map.extend(resolution.as_deref().map(resolved_packages).unwrap_or_default());
            map
        }
    }

    /// The absolute path an include names, if the file exists.
    pub fn resolve(&mut self, fs: &dyn Fs, root: Option<&str>, from_file: &str, raw: &str) -> Option<String> {
        let raw = raw.replace('\\', "/");
        if raw.starts_with('/') {
            return fs.is_file(&raw).then_some(raw);
        }
        if let Some(root) = root {
            if let Some(rest) = raw.strip_prefix("Packages/") {
                let (pkg, inner) = rest.split_once('/').unwrap_or((rest, ""));
                let embedded = format!("{root}/Packages/{pkg}");
                if fs.is_dir(&embedded) {
                    let p = join(&embedded, inner);
                    if fs.is_file(&p) {
                        return Some(p);
                    }
                }
                if let Some(dir) = self.package_dir(fs, root, pkg) {
                    let p = join(&dir, inner);
                    if fs.is_file(&p) {
                        return Some(p);
                    }
                }
            }
            if raw.starts_with("Assets/") {
                let p = join(root, &raw);
                if fs.is_file(&p) {
                    return Some(p);
                }
            }
        }
        let p = join(parent_dir(from_file), &raw);
        if fs.is_file(&p) {
            return Some(p);
        }
        None
    }

    fn parse(&mut self, fs: &dyn Fs, root: Option<&str>, path: &str) {
        let Some(text) = fs.read(path) else {
            self.files.insert(path.to_string(), None);
            return;
        };
        let doc = Doc::new(&text, Lang::Hlsl);
        let decls = analysis::declarations(&doc)
            .into_iter()
            .filter(|d| d.kind.is_named_code())
            .map(|d| foreign(&text, path, d))
            .collect();
        let raws: Vec<String> = includes(&doc).into_iter().map(|i| i.raw).collect();
        let includes = raws.iter().filter_map(|r| self.resolve(fs, root, path, r)).collect();
        self.files.insert(path.to_string(), Some(Parsed { decls, includes }));
    }

    /// Declarations of every file `start` includes, directly or not, as far
    /// as this call's budget of new files allows.
    pub fn closure(&mut self, fs: &dyn Fs, root: Option<&str>, start: &[String]) -> Vec<ForeignDecl> {
        self.closure_within(fs, root, start, NEW_FILES_BUDGET)
    }

    pub fn closure_within(&mut self, fs: &dyn Fs, root: Option<&str>, start: &[String], budget: std::time::Duration) -> Vec<ForeignDecl> {
        let began = std::time::Instant::now();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut queue: VecDeque<String> = start.iter().cloned().collect();
        let mut read_any = false;
        while let Some(path) = queue.pop_front() {
            if !seen.insert(path.clone()) || seen.len() > MAX_FILES {
                continue;
            }
            if !self.files.contains_key(&path) {
                // Always read at least one new file, so every request makes progress.
                if read_any && began.elapsed() >= budget {
                    continue;
                }
                read_any = true;
                self.parse(fs, root, &path);
            }
            if let Some(Some(parsed)) = self.files.get(&path) {
                out.extend(parsed.decls.iter().cloned());
                queue.extend(parsed.includes.iter().cloned());
            }
        }
        out
    }
}

fn foreign(text: &str, path: &str, d: Decl) -> ForeignDecl {
    ForeignDecl {
        position: openidea_plugin::text::position(text, d.name_range.start),
        end_position: openidea_plugin::text::position(text, d.name_range.end),
        name: d.name,
        kind: d.kind,
        detail: d.detail,
        path: path.to_string(),
        name_range: d.name_range,
    }
}

/// Package name → `resolvedPath` from `Library/PackageManager/projectResolution.json`.
fn resolved_packages(json: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else { return map };
    let Some(outputs) = value.get("outputs").and_then(|o| o.as_object()) else { return map };
    for package in outputs.values() {
        if let (Some(name), Some(path)) = (package.get("name").and_then(|n| n.as_str()), package.get("resolvedPath").and_then(|p| p.as_str())) {
            map.insert(name.to_string(), path.replace('\\', "/"));
        }
    }
    map
}

/// `"name": "file:<path>"` entries of a `manifest.json`, without a JSON parser.
fn local_packages(manifest: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = manifest;
    while let Some(i) = rest.find("\"file:") {
        let before = &rest[..i];
        let value_end = rest[i + 6..].find('"').map(|e| i + 6 + e);
        let name = before.rfind(':').and_then(|colon| {
            let key = before[..colon].trim_end();
            let key = key.strip_suffix('"')?;
            let start = key.rfind('"')?;
            Some(key[start + 1..].to_string())
        });
        if let (Some(name), Some(end)) = (name, value_end) {
            out.push((name, rest[i + 6..end].to_string()));
            rest = &rest[end..];
        } else {
            rest = &rest[i + 6..];
        }
    }
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    pub struct MemFs(pub HashMap<String, String>);

    impl Fs for MemFs {
        fn read(&self, path: &str) -> Option<String> {
            self.0.get(path).cloned()
        }
        fn is_file(&self, path: &str) -> bool {
            self.0.contains_key(path)
        }
        fn is_dir(&self, path: &str) -> bool {
            let prefix = format!("{path}/");
            self.0.keys().any(|k| k.starts_with(&prefix))
        }
    }

    #[test]
    fn joins_paths() {
        assert_eq!(join("/a/b", "c.hlsl"), "/a/b/c.hlsl");
        assert_eq!(join("/a/b", "../c.hlsl"), "/a/c.hlsl");
        assert_eq!(join("/a/b", "./d/./e.hlsl"), "/a/b/d/e.hlsl");
    }

    #[test]
    fn reads_local_packages() {
        let m = r#"{ "dependencies": { "com.a": "file:../../x/A", "com.b": "1.0.0", "com.c": "file:c.tgz" } }"#;
        assert_eq!(local_packages(m), vec![("com.a".into(), "../../x/A".into()), ("com.c".into(), "c.tgz".into())]);
    }

    fn fs() -> MemFs {
        let mut f = MemFs::default();
        let urp = "/p/Library/PackageCache/com.unity.render-pipelines.universal@abc123/ShaderLibrary";
        f.0.insert(format!("{urp}/Core.hlsl"), "#include \"Input.hlsl\"\nfloat3 GetCameraPositionWS() { return 0; }\n".into());
        f.0.insert(format!("{urp}/Input.hlsl"), "#define MAX_VISIBLE_LIGHTS 256\nstruct InputData { float3 positionWS; };\n".into());
        f.0.insert("/p/Packages/com.mine/Lib.hlsl".into(), "float Mine() { return 1; }\n".into());
        f.0.insert("/p/Assets/Shaders/Common.hlsl".into(), "#include \"../Other.hlsl\"\n".into());
        f.0.insert("/p/Assets/Other.hlsl".into(), "half4 _Tint;\n".into());
        f.0.insert("/p/Packages/manifest.json".into(), r#"{"dependencies":{"com.local":"file:../../Local"}}"#.into());
        f.0.insert(
            "/p/Library/PackageManager/projectResolution.json".into(),
            r#"{"outputs":{"com.unity.render-pipelines.universal@17.0.4":{"name":"com.unity.render-pipelines.universal","resolvedPath":"/p/Library/PackageCache/com.unity.render-pipelines.universal@abc123"}}}"#.into(),
        );
        f.0.insert("/Local/Inc.hlsl".into(), "float Local() { return 2; }\n".into());
        f
    }

    #[test]
    fn resolves_unity_paths() {
        let fs = fs();
        let mut idx = Index::default();
        let from = "/p/Assets/Shaders/My.shader";
        assert_eq!(
            idx.resolve(&fs, Some("/p"), from, "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl").as_deref(),
            Some("/p/Library/PackageCache/com.unity.render-pipelines.universal@abc123/ShaderLibrary/Core.hlsl")
        );
        assert_eq!(idx.resolve(&fs, Some("/p"), from, "Packages/com.mine/Lib.hlsl").as_deref(), Some("/p/Packages/com.mine/Lib.hlsl"));
        assert_eq!(idx.resolve(&fs, Some("/p"), from, "Common.hlsl").as_deref(), Some("/p/Assets/Shaders/Common.hlsl"));
        assert_eq!(idx.resolve(&fs, Some("/p"), from, "Assets/Other.hlsl").as_deref(), Some("/p/Assets/Other.hlsl"));
        assert_eq!(idx.resolve(&fs, Some("/p"), from, "Packages/com.local/Inc.hlsl").as_deref(), Some("/Local/Inc.hlsl"));
        assert_eq!(idx.resolve(&fs, Some("/p"), from, "Missing.hlsl"), None);
    }

    #[test]
    fn collects_transitive_declarations() {
        let fs = fs();
        let mut idx = Index::default();
        let core = "/p/Library/PackageCache/com.unity.render-pipelines.universal@abc123/ShaderLibrary/Core.hlsl".to_string();
        let decls = idx.closure(&fs, Some("/p"), &[core.clone()]);
        let names: Vec<&str> = decls.iter().map(|d| d.name.as_str()).collect();
        assert!(names.contains(&"GetCameraPositionWS"));
        assert!(names.contains(&"MAX_VISIBLE_LIGHTS"));
        assert!(names.contains(&"InputData"));
        let input = decls.iter().find(|d| d.name == "InputData").unwrap();
        assert!(input.path.ends_with("Input.hlsl"));
        assert_eq!(input.position.line, 1);
    }

    /// The real file system, for measuring against an actual Unity project:
    /// `UNITY_PROJECT=/path/to/project cargo test real_project -- --ignored --nocapture`
    struct StdFs;

    impl Fs for StdFs {
        fn read(&self, path: &str) -> Option<String> {
            std::fs::read_to_string(path).ok()
        }
        fn is_file(&self, path: &str) -> bool {
            std::path::Path::new(path).is_file()
        }
        fn is_dir(&self, path: &str) -> bool {
            std::path::Path::new(path).is_dir()
        }
    }

    #[test]
    #[ignore]
    fn real_project() {
        let root = std::env::var("UNITY_PROJECT").expect("UNITY_PROJECT");
        let mut idx = Index::default();
        let core = idx
            .resolve(&StdFs, Some(&root), &format!("{root}/Assets/x.shader"), "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl")
            .expect("URP Core.hlsl");
        let t = std::time::Instant::now();
        let mut calls = 0;
        loop {
            calls += 1;
            let decls = idx.closure(&StdFs, Some(&root), std::slice::from_ref(&core));
            if let Some(d) = decls.iter().find(|d| d.name == "TransformObjectToHClip") {
                println!("found in {} after {calls} calls, {:?} total, {} files, {} declarations", d.path, t.elapsed(), idx.files.len(), decls.len());
                break;
            }
            assert!(calls < 50, "not found");
        }
        let t = std::time::Instant::now();
        let decls = idx.closure(&StdFs, Some(&root), std::slice::from_ref(&core));
        println!("warm call: {:?} for {} declarations", t.elapsed(), decls.len());
    }

    #[test]
    fn includes_of_a_document() {
        let doc = Doc::new("#include \"A.hlsl\"\n#include_with_pragmas <B.hlsl>\nint x;", Lang::Hlsl);
        let inc = includes(&doc);
        assert_eq!(inc.iter().map(|i| i.raw.as_str()).collect::<Vec<_>>(), ["A.hlsl", "B.hlsl"]);
    }
}
