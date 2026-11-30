//! A small C-like lexer shared by ShaderLab and HLSL.
//!
//! Both languages use `//` and `/* */` comments and `"` strings. HLSL adds a
//! preprocessor; a directive (`#include`, `#pragma`, ...) is one `Directive`
//! lexeme followed by the ordinary lexemes of the rest of its line, which are
//! flagged `in_directive` so callers can treat them specially.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ident,
    /// Digits and the letters glued to them (`1.0f`, `0x1F`, ShaderLab's `2D`).
    Number,
    Str,
    Comment,
    /// `#include`, `#pragma`, ... (the `#` and the directive name).
    Directive,
    Punct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lexeme {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
    /// On the line of a preprocessor directive (after the directive name).
    pub in_directive: bool,
}

impl Lexeme {
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start..self.end]
    }

    pub fn is(&self, src: &str, kind: Kind, text: &str) -> bool {
        self.kind == kind && self.text(src) == text
    }

    pub fn is_punct(&self, src: &str, c: &str) -> bool {
        self.is(src, Kind::Punct, c)
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Lexes `text` (UTF-8). Non-ASCII bytes outside strings and comments become
/// one `Punct` lexeme per character, so ranges stay on char boundaries.
pub fn lex(text: &str) -> Vec<Lexeme> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut in_directive = false;
    // Whether only whitespace has been seen on this line so far (a `#` there starts a directive).
    let mut line_start = true;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            // A directive continues on the next line only after a backslash.
            let continued = in_directive && i > 0 && bytes[i - 1] == b'\\'
                || in_directive && i > 1 && bytes[i - 1] == b'\r' && bytes[i - 2] == b'\\';
            if !continued {
                in_directive = false;
            }
            line_start = true;
            i += 1;
            continue;
        }
        if b == b' ' || b == b'\t' || b == b'\r' || b == 0x0c {
            i += 1;
            continue;
        }
        let start = i;
        let kind;
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            kind = Kind::Comment;
        } else if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i += 2;
            while i < bytes.len() && !(bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/')) {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            kind = Kind::Comment;
        } else if b == b'"' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' && bytes[i] != b'\n' {
                if bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(bytes.len());
            kind = Kind::Str;
        } else if b == b'<' && in_directive && last_directive_is_include(text, &out) {
            // `#include <file>`
            i += 1;
            while i < bytes.len() && bytes[i] != b'>' && bytes[i] != b'\n' {
                i += 1;
            }
            i = (i + 1).min(bytes.len());
            kind = Kind::Str;
        } else if b == b'#' && line_start {
            i += 1;
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            while i < bytes.len() && is_ident_char(bytes[i]) {
                i += 1;
            }
            kind = Kind::Directive;
            out.push(Lexeme { kind, start, end: i, in_directive: false });
            in_directive = true;
            line_start = false;
            continue;
        } else if b.is_ascii_digit() || (b == b'.' && bytes.get(i + 1).is_some_and(|c| c.is_ascii_digit())) {
            while i < bytes.len() {
                let c = bytes[i];
                let exponent_sign = (c == b'+' || c == b'-')
                    && i > start
                    && matches!(bytes[i - 1], b'e' | b'E')
                    && !text[start..i].starts_with("0x");
                if is_ident_char(c) || c == b'.' || exponent_sign {
                    i += 1;
                } else {
                    break;
                }
            }
            kind = Kind::Number;
        } else if is_ident_start(b) {
            while i < bytes.len() && is_ident_char(bytes[i]) {
                i += 1;
            }
            kind = Kind::Ident;
        } else {
            // One character (keep multi-byte UTF-8 together).
            let len = text[i..].chars().next().map_or(1, char::len_utf8);
            i += len;
            kind = Kind::Punct;
        }
        line_start = false;
        out.push(Lexeme { kind, start, end: i, in_directive });
    }
    out
}

/// Whether the current directive is `#include` or `#include_with_pragmas`.
fn last_directive_is_include(text: &str, out: &[Lexeme]) -> bool {
    out.iter()
        .rev()
        .find(|l| l.kind == Kind::Directive)
        .is_some_and(|l| directive_name(l.text(text)).starts_with("include"))
}

/// `#  include` → `include`.
pub fn directive_name(text: &str) -> &str {
    text.trim_start_matches('#').trim_start()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(Kind, String)> {
        lex(src).iter().map(|l| (l.kind, l.text(src).to_string())).collect()
    }

    #[test]
    fn lexes_hlsl() {
        let src = "#include \"Packages/x.hlsl\"\nfloat4 a = 1.0f; // c\n/* d */";
        let k = kinds(src);
        assert_eq!(k[0], (Kind::Directive, "#include".into()));
        assert_eq!(k[1], (Kind::Str, "\"Packages/x.hlsl\"".into()));
        assert!(lex(src)[1].in_directive);
        assert_eq!(k[2], (Kind::Ident, "float4".into()));
        assert!(!lex(src)[2].in_directive);
        assert_eq!(k[5], (Kind::Number, "1.0f".into()));
        assert_eq!(k[7], (Kind::Comment, "// c".into()));
        assert_eq!(k[8], (Kind::Comment, "/* d */".into()));
    }

    #[test]
    fn shaderlab_texture_type_is_one_number() {
        let k = kinds("_MainTex (\"Tex\", 2D) = \"white\" {}");
        assert!(k.contains(&(Kind::Number, "2D".into())));
    }

    #[test]
    fn angle_include_and_exponent() {
        let k = kinds("#include <a/b.h>\nx = 1e-3;");
        assert_eq!(k[1], (Kind::Str, "<a/b.h>".into()));
        assert!(k.contains(&(Kind::Number, "1e-3".into())));
    }

    #[test]
    fn hash_inside_line_is_not_a_directive() {
        let k = kinds("a # b");
        assert_eq!(k[1], (Kind::Punct, "#".into()));
    }

    #[test]
    fn non_ascii_is_kept_whole() {
        let src = "a é b";
        for l in lex(src) {
            assert!(src.is_char_boundary(l.start) && src.is_char_boundary(l.end));
        }
    }
}
