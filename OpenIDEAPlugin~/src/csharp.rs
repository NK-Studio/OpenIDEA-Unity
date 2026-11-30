//! C#: Unity's event functions (`Awake`, `Update`, `OnTriggerEnter`, ...).
//!
//! Unity calls these by name; they are not virtual methods, so the C# language
//! server never offers them. Inside the body of a class that derives from
//! `MonoBehaviour`, `ScriptableObject`, `EditorWindow` or `Editor`, where a member
//! is being declared, this offers the functions the class has not declared yet,
//! as a whole method: `void OnTriggerEnter(Collider other) { }`.

use openidea_plugin::Position;
use openidea_plugin::providers::{CompletionItem, CompletionKind};
use std::ops::Range;

/// A Unity event function: name, parameters, one line of help.
pub struct Message {
    pub name: &'static str,
    pub params: &'static str,
    pub doc: &'static str,
}

const fn m(name: &'static str, params: &'static str, doc: &'static str) -> Message {
    Message { name, params, doc }
}

/// `MonoBehaviour`, in the order they are usually written.
pub const MONO_BEHAVIOUR: &[Message] = &[
    m("Awake", "", "Called when the script instance is loaded, before any Start; also when the object is inactive."),
    m("Start", "", "Called before the first frame update, only if the script is enabled. Can be a coroutine (`IEnumerator Start()`)."),
    m("Update", "", "Called every frame while the behaviour is enabled."),
    m("FixedUpdate", "", "Called every fixed framerate frame (physics step)."),
    m("LateUpdate", "", "Called every frame after all Update functions (cameras that follow objects)."),
    m("OnEnable", "", "Called when the object becomes enabled and active."),
    m("OnDisable", "", "Called when the behaviour becomes disabled or inactive, and before OnDestroy."),
    m("OnDestroy", "", "Called when the MonoBehaviour will be destroyed."),
    m("OnValidate", "", "Editor only: called when the script is loaded or a value changes in the Inspector."),
    m("Reset", "", "Editor only: called when the component is added or Reset is used in the Inspector."),
    m("OnTriggerEnter", "Collider other", "Called when another Collider enters this trigger."),
    m("OnTriggerStay", "Collider other", "Called once per physics update for every Collider touching this trigger."),
    m("OnTriggerExit", "Collider other", "Called when another Collider stops touching this trigger."),
    m("OnCollisionEnter", "Collision collision", "Called when this Collider / Rigidbody starts touching another."),
    m("OnCollisionStay", "Collision collision", "Called once per physics update for every Collider / Rigidbody touching this one."),
    m("OnCollisionExit", "Collision collision", "Called when this Collider / Rigidbody stops touching another."),
    m("OnTriggerEnter2D", "Collider2D other", "2D: called when another Collider2D enters this trigger."),
    m("OnTriggerStay2D", "Collider2D other", "2D: called each physics update while another Collider2D overlaps this trigger."),
    m("OnTriggerExit2D", "Collider2D other", "2D: called when another Collider2D leaves this trigger."),
    m("OnCollisionEnter2D", "Collision2D collision", "2D: called when an incoming collider makes contact."),
    m("OnCollisionStay2D", "Collision2D collision", "2D: called each physics update while colliders are in contact."),
    m("OnCollisionExit2D", "Collision2D collision", "2D: called when a collider stops touching this one."),
    m("OnControllerColliderHit", "ControllerColliderHit hit", "Called when the CharacterController hits a collider while moving."),
    m("OnJointBreak", "float breakForce", "Called when a Joint attached to the same object breaks."),
    m("OnJointBreak2D", "Joint2D brokenJoint", "Called when a Joint2D attached to the same object breaks."),
    m("OnParticleCollision", "GameObject other", "Called when a particle hits a Collider."),
    m("OnParticleTrigger", "", "Called when particles meet the conditions of the Particle System's Triggers module."),
    m("OnParticleSystemStopped", "", "Called when all particles of the system have died and no new ones will be born (Stop Action: Callback)."),
    m("OnMouseDown", "", "Called when the mouse button is pressed over the Collider."),
    m("OnMouseUp", "", "Called when the mouse button is released."),
    m("OnMouseUpAsButton", "", "Called when the mouse button is released over the same Collider it was pressed on."),
    m("OnMouseEnter", "", "Called when the mouse enters the Collider."),
    m("OnMouseOver", "", "Called every frame while the mouse is over the Collider."),
    m("OnMouseExit", "", "Called when the mouse is no longer over the Collider."),
    m("OnMouseDrag", "", "Called while the mouse button is held after being pressed over the Collider."),
    m("OnBecameVisible", "", "Called when the renderer became visible by any camera."),
    m("OnBecameInvisible", "", "Called when the renderer is no longer visible by any camera."),
    m("OnApplicationFocus", "bool hasFocus", "Called when the application gains or loses focus."),
    m("OnApplicationPause", "bool pauseStatus", "Called when the application pauses or resumes."),
    m("OnApplicationQuit", "", "Called on all objects before the application quits."),
    m("OnGUI", "", "Called for rendering and handling immediate-mode GUI events."),
    m("OnDrawGizmos", "", "Draws gizmos in the Scene view, always."),
    m("OnDrawGizmosSelected", "", "Draws gizmos in the Scene view when the object is selected."),
    m("OnAnimatorMove", "", "Called to process root motion; override it to move the object yourself."),
    m("OnAnimatorIK", "int layerIndex", "Called to set up inverse kinematics before the Animator writes IK."),
    m("OnTransformParentChanged", "", "Called when the parent of the transform changed."),
    m("OnTransformChildrenChanged", "", "Called when the list of children of the transform changed."),
    m("OnBeforeTransformParentChanged", "", "Called just before the parent of the transform changes."),
    m("OnRectTransformDimensionsChange", "", "Called when the dimensions of a RectTransform change."),
    m("OnCanvasGroupChanged", "", "Called when the state of a parent CanvasGroup changes."),
    m("OnWillRenderObject", "", "Called once per camera when the object is visible and not a UI element."),
    m("OnRenderObject", "", "Called after the camera has rendered the scene (built-in pipeline; in SRPs only for some cameras)."),
    m("OnPreCull", "", "Built-in pipeline: called before the camera culls the scene."),
    m("OnPreRender", "", "Built-in pipeline: called before the camera starts rendering."),
    m("OnPostRender", "", "Built-in pipeline: called after the camera finishes rendering."),
    m("OnRenderImage", "RenderTexture source, RenderTexture destination", "Built-in pipeline: post-processes the camera's image."),
    m("OnAudioFilterRead", "float[] data, int channels", "Inserts a custom filter in the audio chain (runs on the audio thread)."),
];

/// `ScriptableObject`.
pub const SCRIPTABLE_OBJECT: &[Message] = &[
    m("Awake", "", "Called when the ScriptableObject instance is created or loaded."),
    m("OnEnable", "", "Called when the object is loaded (and after a domain reload)."),
    m("OnDisable", "", "Called when the ScriptableObject goes out of scope or before a domain reload."),
    m("OnDestroy", "", "Called when the ScriptableObject will be destroyed."),
    m("OnValidate", "", "Editor only: called when the asset is loaded or a value changes in the Inspector."),
    m("Reset", "", "Editor only: called when the asset is created or Reset is used in the Inspector."),
];

/// `UnityEditor.EditorWindow`.
pub const EDITOR_WINDOW: &[Message] = &[
    m("CreateGUI", "", "Builds the window's UI Toolkit content; called after OnEnable once the root element is ready."),
    m("OnGUI", "", "Draws the window's immediate-mode GUI."),
    m("Awake", "", "Called as the window is opened."),
    m("OnEnable", "", "Called when the window is loaded."),
    m("OnDisable", "", "Called when the window goes out of scope."),
    m("OnDestroy", "", "Called when the window is closed."),
    m("Update", "", "Called multiple times per second on all visible windows."),
    m("OnFocus", "", "Called when the window gets keyboard focus."),
    m("OnLostFocus", "", "Called when the window loses keyboard focus."),
    m("OnHierarchyChange", "", "Called when an object or group of objects in the hierarchy changes."),
    m("OnProjectChange", "", "Called whenever the project changes."),
    m("OnSelectionChange", "", "Called whenever the selection changes."),
    m("OnInspectorUpdate", "", "Called at 10 frames per second to let the Inspector update."),
    m("OnValidate", "", "Called when the window is loaded or a serialized value changes."),
];

/// `UnityEditor.Editor` (custom inspectors; `OnInspectorGUI` is an override the language server offers).
pub const EDITOR: &[Message] = &[
    m("OnEnable", "", "Called when the inspected object is selected."),
    m("OnDisable", "", "Called when the editor goes out of scope."),
    m("OnDestroy", "", "Called when the editor is destroyed."),
    m("OnSceneGUI", "", "Lets the editor handle events and draw handles in the Scene view."),
    m("Awake", "", "Called when the editor is created."),
];

/// The event functions of classes deriving (directly) from `base`. An unknown base
/// that is not an interface is taken as a `MonoBehaviour` subclass: most Unity
/// scripts derive from a project base class that derives from it.
pub fn messages_for(base: &str) -> (&'static [Message], bool) {
    match base {
        "MonoBehaviour" | "NetworkBehaviour" | "UIBehaviour" => (MONO_BEHAVIOUR, true),
        "ScriptableObject" | "ScriptableSingleton" => (SCRIPTABLE_OBJECT, true),
        "EditorWindow" => (EDITOR_WINDOW, true),
        "Editor" => (EDITOR, true),
        _ if is_interface(base) => (&[], true),
        _ => (MONO_BEHAVIOUR, false),
    }
}

fn is_interface(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() > 1 && b[0] == b'I' && b[1].is_ascii_uppercase()
}

// --- completion ----------------------------------------------------------------------

/// The event functions to offer at `at`: the whole method, `void Name(params) { }`
/// (without `void` when the return type is already typed).
pub fn completion(text: &str, at: Position) -> Vec<CompletionItem> {
    let Some(offset) = openidea_plugin::text::offset(text, at) else { return Vec::new() };
    let (word, _) = crate::features::word_at(text, offset);
    let Some(site) = site(text, word.start) else { return Vec::new() };
    if site.base.is_empty() {
        return Vec::new();
    }
    let (messages, known) = messages_for(&site.base);
    messages
        .iter()
        .enumerate()
        .filter(|(_, msg)| !site.declared.iter().any(|d| d == msg.name))
        .map(|(i, msg)| {
            let signature = format!("void {}({})", msg.name, msg.params);
            // Shown with its parameters, `OnTriggerEnter(Collider other)`, so it stands apart from
            // classes of the same name (Visual Scripting's `OnTriggerEnter` unit); typing matches the name.
            let mut it = CompletionItem::new(&format!("{}({})", msg.name, msg.params), CompletionKind::Method);
            it.detail = Some(if known { "Unity event function".into() } else { format!("Unity event function (if {} is a MonoBehaviour)", site.base) });
            it.documentation = Some(format!("```csharp\n{signature}\n```\n{}", msg.doc));
            // Ahead of the language server's items of equal score (CodeMirror compares `sortText`
            // with localeCompare, where punctuation sorts before digits and letters), like Rider.
            it.sort_text = Some(format!("!{i:03}"));
            it.filter_text = Some(msg.name.to_string());
            let head = if site.has_return_type { format!("{}({})", msg.name, msg.params) } else { signature };
            it.insert_text = format!("{head}\n{{\n\t$0\n}}");
            it.snippet = true;
            it
        })
        .collect()
}

// --- a small C# scanner ------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Tok {
    Word(Range<usize>),
    Punct(u8, usize),
}

pub(crate) fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// Words and punctuation of C# code, without comments, strings and characters.
pub(crate) fn tokens(text: &str) -> Vec<Tok> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                i += 1;
            }
            i += 2;
        } else if c == b'"' || ((c == b'@' || c == b'$') && matches!(b.get(i + 1), Some(b'"' | b'@' | b'$'))) {
            // "...", @"...", $"...", $@"..." (an interpolation's braces are skipped with the string).
            let mut verbatim = false;
            while i < b.len() && b[i] != b'"' {
                verbatim |= b[i] == b'@';
                i += 1;
            }
            i += 1;
            while i < b.len() {
                // `""` in a verbatim string, `\x` in a regular one.
                if (verbatim && b[i] == b'"' && b.get(i + 1) == Some(&b'"')) || (!verbatim && b[i] == b'\\') {
                    i += 2;
                } else if b[i] == b'"' || (!verbatim && b[i] == b'\n') {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
        } else if c == b'\'' {
            i += 1;
            while i < b.len() && b[i] != b'\'' && b[i] != b'\n' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else if is_word(c) {
            let s = i;
            while i < b.len() && is_word(b[i]) {
                i += 1;
            }
            out.push(Tok::Word(s..i));
        } else {
            if !c.is_ascii_whitespace() {
                out.push(Tok::Punct(c, i));
            }
            i += 1;
        }
    }
    out
}

pub(crate) fn start(t: &Tok) -> usize {
    match t {
        Tok::Word(r) => r.start,
        Tok::Punct(_, i) => *i,
    }
}

/// Where Unity event functions can be offered.
#[derive(Debug, PartialEq, Eq)]
pub struct Site {
    /// The class's first base type (`MonoBehaviour`, `Enemy`, ...).
    pub base: String,
    /// Methods the class already declares.
    pub declared: Vec<String>,
    /// The member's modifiers and return type typed before the caret's word (`private void`).
    pub has_return_type: bool,
}

const MODIFIERS: &[&str] = &["public", "private", "protected", "internal", "new", "static", "async", "unsafe"];
const RETURN_TYPES: &[&str] = &["void", "IEnumerator"];

/// The class body around the caret's word (starting at `word_start`), when a
/// member is being declared there.
pub fn site(text: &str, word_start: usize) -> Option<Site> {
    let toks = tokens(text);
    // Braces before the caret: for each, the class header it opens (if any).
    let mut stack: Vec<(Option<String>, usize)> = Vec::new(); // (class base, index of `{`)
    let mut last_boundary = 0; // index after the last `;`, `{`, `}` or `]`
    let before = toks.iter().position(|t| start(t) >= word_start).unwrap_or(toks.len());
    for (i, t) in toks[..before].iter().enumerate() {
        match t {
            Tok::Punct(b'{', _) => {
                stack.push((class_header(text, &toks[last_boundary..i]), i));
                last_boundary = i + 1;
            }
            Tok::Punct(b'}', _) => {
                stack.pop();
                last_boundary = i + 1;
            }
            Tok::Punct(b';' | b']', _) => last_boundary = i + 1,
            _ => {}
        }
    }
    let (Some(base), open) = stack.last()?.clone() else { return None };
    // Only modifiers and a return type between the last member and the caret's word.
    let mut has_return_type = false;
    for t in &toks[last_boundary..before] {
        let Tok::Word(r) = t else { return None };
        let w = &text[r.clone()];
        if RETURN_TYPES.contains(&w) {
            has_return_type = true;
        } else if !MODIFIERS.contains(&w) {
            return None;
        }
    }
    Some(Site { base, declared: declared_methods(text, &toks, open), has_return_type })
}

/// `class Name<T> : Base, IFoo where ...` → the first base, when the header is a class's.
pub(crate) fn class_header(text: &str, header: &[Tok]) -> Option<String> {
    let words: Vec<&str> = header.iter().filter_map(|t| if let Tok::Word(r) = t { Some(&text[r.clone()]) } else { None }).collect();
    if !words.contains(&"class") {
        return None;
    }
    let colon = header.iter().position(|t| matches!(t, Tok::Punct(b':', _)));
    // The first word after `:`, skipping a namespace qualifier (`UnityEngine.MonoBehaviour`).
    let base = colon.and_then(|c| {
        let mut name = None;
        for t in &header[c + 1..] {
            match t {
                Tok::Word(r) => name = Some(text[r.clone()].to_string()),
                Tok::Punct(b'.', _) => {}
                _ => break,
            }
        }
        name
    });
    Some(base.unwrap_or_default())
}

/// Names followed by `(` directly in the class body that opens at `toks[open]`.
fn declared_methods(text: &str, toks: &[Tok], open: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut parens = 0usize;
    for (i, t) in toks.iter().enumerate().skip(open + 1) {
        match t {
            Tok::Punct(b'{', _) => depth += 1,
            Tok::Punct(b'}', _) => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            Tok::Punct(b'(', _) => {
                if depth == 0
                    && parens == 0
                    && let Some(Tok::Word(r)) = i.checked_sub(1).map(|p| &toks[p])
                {
                    out.push(text[r.clone()].to_string());
                }
                parens += 1;
            }
            Tok::Punct(b')', _) => parens = parens.saturating_sub(1),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(src: &str) -> Option<Site> {
        let offset = src.find('|').unwrap();
        let text = src.replacen('|', "", 1);
        let b = text.as_bytes();
        let mut s = offset;
        while s > 0 && is_word(b[s - 1]) {
            s -= 1;
        }
        site(&text, s)
    }

    const CLASS: &str = "using UnityEngine;\n\npublic class TestCode : MonoBehaviour\n{\n    public PanelRenderer renderer;\n\n    void Start()\n    {\n        var s = \"{ not a brace\"; var c = '{';\n    }\n\n    void Update()\n    {\n    }\n";

    #[test]
    fn class_body_of_a_mono_behaviour() {
        let s = at(&format!("{CLASS}    OnTri|\n}}\n")).unwrap();
        assert_eq!(s.base, "MonoBehaviour");
        assert_eq!(s.declared, ["Start", "Update"]);
        assert!(!s.has_return_type);
        let s = at(&format!("{CLASS}    private void OnTri|\n}}\n")).unwrap();
        assert!(s.has_return_type);
        // An attribute before the member.
        assert!(at(&format!("{CLASS}    [ContextMenu(\"x\")] OnV|\n}}\n")).is_some());
    }

    #[test]
    fn not_in_method_bodies_expressions_or_fields() {
        assert!(at("public class A : MonoBehaviour\n{\n    void Start()\n    {\n        Upd|\n    }\n}\n").is_none());
        assert!(at("public class A : MonoBehaviour\n{\n    public int x = Upd|\n}\n").is_none());
        assert!(at("public class A : MonoBehaviour\n{\n    public PanelRenderer Upd|\n}\n").is_none());
        assert!(at("namespace N\n{\n    Upd|\n}\n").is_none());
        assert!(at("public struct S\n{\n    Upd|\n}\n").is_none());
    }

    #[test]
    fn completion_items() {
        let src = format!("{CLASS}    OnTri\n}}\n");
        let at = openidea_plugin::text::position(&src, src.find("OnTri").unwrap() + 5);
        let items = completion(&src, at);
        let names: Vec<_> = items.iter().filter_map(|i| i.filter_text.as_deref()).collect();
        assert!(names.contains(&"OnTriggerEnter") && names.contains(&"Awake"));
        assert!(!names.contains(&"Start") && !names.contains(&"Update"), "declared ones are left out");
        let t = items.iter().find(|i| i.filter_text.as_deref() == Some("OnTriggerEnter")).unwrap();
        assert_eq!(t.label, "OnTriggerEnter(Collider other)");
        assert!(t.sort_text.as_deref().is_some_and(|s| s.starts_with('!')));
        assert_eq!(items.iter().find(|i| i.filter_text.as_deref() == Some("Awake")).unwrap().label, "Awake()");
        assert_eq!(t.insert_text, "void OnTriggerEnter(Collider other)\n{\n\t$0\n}");
        assert!(t.snippet);

        let src = format!("{CLASS}    private IEnumerator Sta\n}}\n");
        let at = openidea_plugin::text::position(&src, src.find("Sta\n").unwrap() + 3);
        assert!(completion(&src, at).iter().all(|i| !i.insert_text.starts_with("void")));
        // A class without a base gets nothing.
        let src = "class A\n{\n    Upd\n}\n";
        assert!(completion(src, openidea_plugin::text::position(src, src.find("Upd").unwrap() + 3)).is_empty());
    }

    #[test]
    fn bases() {
        assert_eq!(at("namespace N {\n class A : UnityEngine.ScriptableObject, IFoo\n {\n  On|\n }\n}").unwrap().base, "ScriptableObject");
        assert_eq!(at("class A<T> : Enemy<T> where T : class\n{\n  On|\n}").unwrap().base, "Enemy");
        assert_eq!(at("class A\n{\n  On|\n}").unwrap().base, "");
        assert_eq!(messages_for("IDisposable").0.len(), 0);
        assert!(!messages_for("Enemy").1);
    }
}
