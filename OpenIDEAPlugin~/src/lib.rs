//! Unity Shaders for OpenIDEA: ShaderLab (`.shader`) and HLSL (`.hlsl`,
//! `.hlsli`, `.cginc`, `.compute`, ...) in Unity projects.
//!
//! - C#: Unity's event functions (`Awake`, `OnTriggerEnter`, ...) in
//!   MonoBehaviour / ScriptableObject / EditorWindow / Editor classes.
//! - `syntax`: highlighting (ShaderLab and the HLSL inside its
//!   `HLSLPROGRAM` / `CGPROGRAM` blocks), structure view and folding.
//! - `providers` / `hover` / `language_features`: completion, hover, go to
//!   declaration and clickable `#include`s, following includes into
//!   `Packages/...` (resolved like Unity does, through
//!   `Library/PackageManager/projectResolution.json`).

mod analysis;
mod csharp;
mod delegates;
mod data;
mod features;
mod format;
mod includes;
mod lexer;
mod tags;

use analysis::{Doc, Lang};
use features::Ctx;
use includes::{Fs, Index};
use openidea_plugin::hover::{Hover, HoverProvider};
use openidea_plugin::language_features::{DocumentLink, FormatOptions, LanguageFeatures};
use openidea_plugin::providers::{CompletionItem, Document, Providers};
use openidea_plugin::syntax::{Fold, Symbol, SyntaxProvider, Token};
use openidea_plugin::{Error, FileKind, Invocation, Location, Plugin, Position, Project, Range, TextEdit, host, register_plugin, text};

#[derive(Default)]
pub struct UnityShaders {
    index: Index,
    /// `Library/OpenIDEA/delegates.json` of the last C# project, by (root, size, modified).
    delegates: Option<((String, u64, Option<u64>), delegates::Index)>,
}

impl UnityShaders {
    /// The delegate index the Unity package wrote into the document's project, re-read when it changes.
    fn delegate_index(&mut self, doc_path: &str) -> Option<&delegates::Index> {
        let project = host::project_of(doc_path)?;
        let root = slashes(&project.root().ok()?);
        let path = format!("{}/{}", root.trim_end_matches('/'), delegates::INDEX_PATH);
        let stat = project.stat(&path).ok()?;
        let key = (root, stat.size, stat.modified);
        if self.delegates.as_ref().is_none_or(|(k, _)| *k != key) {
            let parsed = delegates::Index::parse(&project.read_file(&path).ok()?)?;
            self.delegates = Some((key, parsed));
        }
        self.delegates.as_ref().map(|(_, i)| i)
    }
}

impl Plugin for UnityShaders {
    fn run_command(&mut self, id: &str, _ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
        Err(Error::NotFound(format!("command {id}")))
    }
}

impl SyntaxProvider for UnityShaders {
    fn highlights(&mut self, language: &str, text: &str) -> Vec<Token> {
        let doc = Doc::new(text, Lang::from_id(language));
        let decls = analysis::declarations(&doc);
        analysis::highlights(&doc, &decls)
    }

    fn outline(&mut self, language: &str, text: &str) -> Vec<Symbol> {
        let doc = Doc::new(text, Lang::from_id(language));
        analysis::outline(&analysis::declarations(&doc))
    }

    fn folding(&mut self, language: &str, text: &str) -> Vec<Fold> {
        analysis::folding(&Doc::new(text, Lang::from_id(language)))
    }
}

/// Files of the open project (`project.read`). `Library/PackageCache` is inside
/// the Unity project, so the packages' shader libraries are readable too.
struct ProjectFs {
    project: Option<Project>,
}

impl ProjectFs {
    fn kind(&self, path: &str) -> Option<FileKind> {
        self.project.as_ref()?.stat(path).ok().map(|s| s.kind)
    }
}

impl Fs for ProjectFs {
    fn read(&self, path: &str) -> Option<String> {
        self.project.as_ref()?.read_file(path).ok()
    }

    fn is_file(&self, path: &str) -> bool {
        self.kind(path) == Some(FileKind::File)
    }

    fn is_dir(&self, path: &str) -> bool {
        self.kind(path) == Some(FileKind::Directory)
    }
}

fn slashes(path: &str) -> String {
    path.replace('\\', "/")
}

/// Runs `f` with the document's analysis and file access.
fn with_doc<R>(index: &mut Index, doc: &Document, f: impl FnOnce(&Doc, &mut Index, &Ctx) -> R) -> R {
    let project = host::project_of(&doc.path);
    // Without `project.read` there is no root: includes are not followed.
    let root = project.as_ref().and_then(|p| p.root().ok()).map(|r| slashes(&r));
    let fs = ProjectFs { project };
    let ctx = Ctx { fs: &fs, root, path: slashes(&doc.path) };
    let parsed = Doc::new(&doc.text, Lang::from_id(&doc.language));
    f(&parsed, index, &ctx)
}

impl Providers for UnityShaders {
    fn completion(&mut self, doc: &Document, at: Position, _trigger: Option<&str>) -> Vec<CompletionItem> {
        if doc.language == "csharp" {
            let mut items = csharp::completion(&doc.text, at);
            if let Some(offset) = openidea_plugin::text::offset(&doc.text, at) {
                let (word, _) = features::word_at(&doc.text, offset);
                if let Some(index) = self.delegate_index(&doc.path) {
                    items.extend(delegates::completion(&doc.text, word.start, index));
                }
            }
            return items;
        }
        with_doc(&mut self.index, doc, |d, idx, ctx| features::completion(d, at, idx, ctx))
    }

    fn definition(&mut self, doc: &Document, at: Position) -> Vec<Location> {
        with_doc(&mut self.index, doc, |d, idx, ctx| features::definition(d, at, idx, ctx))
    }
}

impl HoverProvider for UnityShaders {
    fn hover(&mut self, doc: &Document, at: Position) -> Option<Hover> {
        with_doc(&mut self.index, doc, |d, idx, ctx| features::hover(d, at, idx, ctx)).map(|(md, range)| Hover::new(md).range(range))
    }
}

impl LanguageFeatures for UnityShaders {
    fn format(&mut self, doc: &Document, range: Option<Range>, options: FormatOptions) -> Result<Vec<TextEdit>, Error> {
        let parsed = Doc::new(&doc.text, Lang::from_id(&doc.language));
        let options = format::Options { tab_size: (options.tab_size as usize).max(1), insert_spaces: options.insert_spaces };
        let lines = range.map(|r| r.start.line..r.end.line);
        Ok(format::format(&parsed, options, lines)
            .into_iter()
            .map(|e| TextEdit {
                range: Range { start: text::position(&doc.text, e.range.start), end: text::position(&doc.text, e.range.end) },
                text: e.text,
            })
            .collect())
    }

    fn document_links(&mut self, doc: &Document) -> Vec<DocumentLink> {
        with_doc(&mut self.index, doc, |d, idx, ctx| features::document_links(d, idx, ctx))
            .into_iter()
            .map(|(range, target)| DocumentLink { range, target })
            .collect()
    }
}

register_plugin!(UnityShaders, syntax, providers, hover, language_features);
