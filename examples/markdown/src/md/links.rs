//! Addresses: bare ones found in text, as `linkify-it` finds them, and their normal form, as
//! `mdurl` writes it. Those two are what markdown-it uses, which this parser is compared with.

use std::{ops::Range, sync::LazyLock};

use fancy_regex::Regex;

pub struct Found {
    pub range: Range<usize>,
    pub url: String,
}

struct Patterns {
    schema: Regex,
    http: Regex,
    no_http: Regex,
    mailto: Regex,
    fuzzy_link: Regex,
    fuzzy_email: Regex,
}

static PATTERNS: LazyLock<Patterns> = LazyLock::new(|| {
    let zpcc = r"\p{Z}|\p{P}|\p{Cc}";
    let zcc = r"\p{Z}|\p{Cc}";
    let separators = r"[><\x{ff5c}]";
    let letter = format!(r"(?:(?!{separators}|{zpcc})(?s:.))");
    let ip4 = r"(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)";
    let auth = format!(r"(?:(?:(?!{zcc}|[@/\[\]()]).){{1,50}}@)?");
    let port = r"(?::(?:6(?:[0-4]\d{3}|5(?:[0-4]\d{2}|5(?:[0-2]\d|3[0-5])))|[1-5]?\d{1,4}))?";
    let terminator = format!(r"(?=$|{separators}|{zpcc})(?!-|_|:\d|\.-|\.(?!$|{zpcc}))");
    let path = [
        format!(r#"(?:[/?#](?:(?!{zcc}|{separators}|[()\[\]{{}}.,"'?!\-;]).|"#),
        format!(r"\[(?:(?!{zcc}|\]).)*\]|"),
        format!(r"\((?:(?!{zcc}|[)]).)*\)|"),
        format!(r"\{{(?:(?!{zcc}|[}}]).)*\}}|"),
        format!(r#"\"(?:(?!{zcc}|["]).)+\"|"#),
        format!(r"'(?:(?!{zcc}|[']).)+'|"),
        format!(r"'(?={letter}|[-])|"),
        r"\.{2,}[a-zA-Z0-9%/&]|".to_owned(),
        format!(r"\.(?!{zcc}|[.]|$)|"),
        r"\-+|".to_owned(),
        format!(r",(?!{zcc}|$)|;(?!{zcc}|$)|\!+(?!{zcc}|[!]|$)|\?(?!{zcc}|[?]|$))+|/)?"),
    ]
    .concat();
    let email_name = r#"[\-;:&=\+\$,\.a-zA-Z0-9_][\-;:&=\+\$,"\.a-zA-Z0-9_]{0,63}"#;
    let xn = r"xn--[a-z0-9\-]{1,59}";
    let root = format!(r"(?:{xn}|{letter}{{1,63}})");
    let domain = format!(r"(?:{xn}|(?:{letter})|(?:{letter}(?:-|{letter}){{0,61}}{letter}))");
    let host = format!(r"(?:(?:(?:(?:{domain})\.)*{domain}))");
    let two = "a[cdefgilmnoqrstuwxz]|b[abdefghijmnorstvwyz]|c[acdfghiklmnoruvwxyz]|d[ejkmoz]|e[cegrstu]|f[ijkmor]|\
               g[abdefghilmnpqrstuwy]|h[kmnrtu]|i[delmnoqrst]|j[emop]|k[eghimnprwyz]|l[abcikrstuvy]|\
               m[acdeghklmnopqrstuvwxyz]|n[acefgilopruz]|om|p[aefghklmnrstwy]|qa|r[eosuw]|s[abcdeghijklmnortuvxyz]|\
               t[cdfghjklmnortvwz]|u[agksyz]|v[aceginu]|w[fs]|y[et]|z[amw]";
    let tlds = format!("biz|com|edu|gov|net|org|pro|web|xxx|aero|asia|coop|info|museum|name|shop|рф|{two}|{xn}");
    let fuzzy_host = format!(r"(?:{ip4}|(?:(?:(?:{domain})\.)+(?:{tlds})))");
    let fuzzy_named = format!(r"(?:(?:(?:{domain})\.)+(?:{tlds}))");
    let make = |pattern: String| Regex::new(&pattern).expect("a constant pattern");
    Patterns {
        schema: make(format!(r"(?i)(^|(?!_)(?:[><\x{{ff5c}}]|{zpcc}))(http:|https:|ftp:|//|mailto:)")),
        http: make(format!(r"(?i)^//{auth}{host}{port}{terminator}{path}")),
        no_http: make(format!(r"(?i)^{auth}(?:localhost|(?:(?:{domain})\.)+{root}){port}{terminator}{path}")),
        mailto: make(format!(r"(?i)^{email_name}@{host}{terminator}")),
        fuzzy_link: make(format!(
            r"(?i)(^|(?![.:/\-_@])(?:[$+<=>^`|\x{{ff5c}}]|{zpcc}))((?![$+<=>^`|\x{{ff5c}}]){fuzzy_named}{port}{terminator}{path})"
        )),
        fuzzy_email: make(format!(r#"(?i)(^|{separators}|"|\(|{zcc})({email_name}@{fuzzy_host}{terminator})"#)),
    }
});

/// The bare addresses in `text`.
pub fn find(text: &str) -> Vec<Found> {
    // Most text has none, and then none of the slow patterns runs.
    if !text.contains(['.', '@', '/', ':']) {
        return vec![];
    }
    let p = &*PATTERNS;
    let mut all: Vec<(Range<usize>, Option<&'static str>)> = vec![];
    let mut at = 0;
    while let Ok(Some(found)) = p.schema.captures_from_pos(text, at) {
        let (whole, lead, schema) = (found.get(0).unwrap(), found.get(1).unwrap(), found.get(2).unwrap());
        at = whole.end();
        let rest = &text[whole.end()..];
        let length = |pattern: &Regex| pattern.find(rest).ok().flatten().map_or(0, |m| m.end());
        let (length, prefix) = match schema.as_str().to_ascii_lowercase().as_str() {
            "mailto:" => (length(&p.mailto), ""),
            // Not after a protocol whose name is wrong.
            "//" if whole.end() >= 3 && matches!(text.as_bytes()[whole.end() - 3], b':' | b'/') => (0, ""),
            "//" => (length(&p.no_http), "http:"),
            _ => (length(&p.http), ""),
        };
        if length > 0 {
            all.push((lead.end()..whole.end() + length, Some(prefix)));
        }
    }
    for (pattern, prefix) in [(&p.fuzzy_email, "mailto:"), (&p.fuzzy_link, "http://")] {
        let mut at = 0;
        while let Ok(Some(found)) = pattern.captures_from_pos(text, at) {
            let (whole, lead) = (found.get(0).unwrap(), found.get(1).unwrap());
            at = whole.end();
            all.push((lead.end()..whole.end(), Some(prefix)));
        }
    }
    // The first counts, and of those that start together the longest.
    all.sort_by_key(|(range, _)| (range.start, std::cmp::Reverse(range.end)));
    let mut end = 0;
    let mut out = vec![];
    for (range, prefix) in all {
        if range.start < end {
            continue;
        }
        end = range.end;
        let url = format!("{}{}", prefix.unwrap_or_default(), &text[range.clone()]);
        out.push(Found { range, url });
    }
    out
}

/// Escapes what an address may not hold, and leaves what is escaped already.
pub fn normalize(url: &str) -> String {
    let bytes = url.trim().as_bytes();
    let mut out = String::with_capacity(url.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let escaped = b == b'%' && bytes.get(i + 1..i + 3).is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit));
        if escaped || b.is_ascii_alphanumeric() || b";/?:@&=+$,-_.!~*'()#".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
        i += 1;
    }
    out
}
