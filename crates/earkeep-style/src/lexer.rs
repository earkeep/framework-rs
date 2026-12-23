use std::fmt;

/// A mistake in a style, and where: a byte offset into the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub at: usize,
    pub message: String,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for ParseError {}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    /// `flex-start`, `-webkit-x`
    Ident(String),
    /// `rgb(`
    Function(String),
    Number(f32),
    /// `12px`; the unit in lower case, `%` for percent
    Dimension(f32, String),
    /// `#fff`
    Hash(String),
    Text(String),
    /// `$accent`
    Token(String),
    Punct(char),
    /// `<=`, `>=`
    AtMost,
    AtLeast,
    End,
}

impl fmt::Display for Tok {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tok::Ident(s) => write!(f, "`{s}`"),
            Tok::Function(s) => write!(f, "`{s}(`"),
            Tok::Number(n) => write!(f, "`{n}`"),
            Tok::Dimension(n, u) => write!(f, "`{n}{u}`"),
            Tok::Hash(s) => write!(f, "`#{s}`"),
            Tok::Text(s) => write!(f, "{s:?}"),
            Tok::Token(s) => write!(f, "`${s}`"),
            Tok::Punct(c) => write!(f, "`{c}`"),
            Tok::AtMost => f.write_str("`<=`"),
            Tok::AtLeast => f.write_str("`>=`"),
            Tok::End => f.write_str("the end"),
        }
    }
}

pub(crate) fn lex(css: &str) -> Result<Vec<(Tok, usize)>, ParseError> {
    let b = css.as_bytes();
    let name = |c: u8| c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c >= 0x80;
    let digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    let end_of = |mut i: usize| {
        while i < b.len() && name(b[i]) {
            i += 1;
        }
        i
    };
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let (c, at) = (b[i], i);
        let next = b.get(i + 1).copied().unwrap_or(0);
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'/' && next == b'*' {
            i = css[i + 2..].find("*/").map_or(b.len(), |n| i + 2 + n + 2);
            continue;
        }
        let number = digit(i)
            || (c == b'.' && digit(i + 1))
            || ((c == b'-' || c == b'+') && (digit(i + 1) || (next == b'.' && digit(i + 2))));
        let tok = if number {
            i += 1;
            while digit(i) || (b.get(i) == Some(&b'.') && digit(i + 1)) {
                i += 1;
            }
            let value = css[at..i].parse().map_err(|_| ParseError { at, message: "not a number".into() })?;
            if b.get(i) == Some(&b'%') {
                i += 1;
                Tok::Dimension(value, "%".into())
            } else if b.get(i).is_some_and(|c| c.is_ascii_alphabetic()) {
                let start = i;
                i = end_of(i);
                Tok::Dimension(value, css[start..i].to_ascii_lowercase())
            } else {
                Tok::Number(value)
            }
        } else if c == b'#' && name(next) {
            i = end_of(i + 1);
            Tok::Hash(css[at + 1..i].into())
        } else if c == b'$' && name(next) {
            i = end_of(i + 1);
            Tok::Token(css[at + 1..i].into())
        } else if c == b'"' || c == b'\'' {
            i += 1;
            while i < b.len() && b[i] != c {
                i += 1;
            }
            i += 1;
            let text = css.get(at + 1..i - 1).filter(|_| i <= b.len());
            Tok::Text(text.ok_or(ParseError { at, message: "this string does not end".into() })?.into())
        } else if name(c) {
            i = end_of(i);
            if b.get(i) == Some(&b'(') {
                i += 1;
                Tok::Function(css[at..i - 1].to_ascii_lowercase())
            } else {
                Tok::Ident(css[at..i].into())
            }
        } else if next == b'=' && (c == b'<' || c == b'>') {
            i += 2;
            if c == b'<' { Tok::AtMost } else { Tok::AtLeast }
        } else {
            i += 1;
            Tok::Punct(c as char)
        };
        out.push((tok, at));
    }
    out.push((Tok::End, css.len()));
    Ok(out)
}
