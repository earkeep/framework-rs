//! A document as HTML, the way markdown-it writes it: what the parser is tested with, and what a
//! copy puts on the clipboard. Every value is escaped.

use super::{
    inline::unescape,
    node::{Align, Doc, Id, Kind, Mark, ROOT},
};

pub fn render(doc: &Doc) -> String {
    let mut out = String::new();
    write(doc, ROOT, &mut out);
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Whether a picture is somewhere else. Such a one is never fetched: whoever wrote the text could
/// have put what they read into its address.
pub fn is_remote(url: &str) -> bool {
    let read: String = url.chars().filter(|c| *c > ' ').collect();
    let scheme = read.split_once(':').map(|(s, _)| s.to_ascii_lowercase()).filter(|s| {
        s.starts_with(|c: char| c.is_ascii_alphabetic())
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
    });
    match scheme.as_deref() {
        Some("data" | "blob") => false,
        Some(_) => true,
        None => read.starts_with(['/', '\\']) && read[1..].starts_with(['/', '\\']),
    }
}

/// An address, unless following it could run something.
pub fn safe_url(url: &str) -> &str {
    let mut bytes = vec![];
    let raw = url.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        let hex =
            (raw[i] == b'%').then(|| url.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        bytes.push(hex.unwrap_or(raw[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    let read = String::from_utf8_lossy(&bytes).trim().to_ascii_lowercase();
    let image = ["gif", "png", "jpeg", "webp"].iter().any(|t| read.starts_with(&format!("data:image/{t};")));
    let runs = ["javascript:", "vbscript:", "file:", "data:"].iter().any(|s| read.starts_with(s));
    if runs && !image { "" } else { url }
}

fn write(doc: &Doc, id: Id, out: &mut String) {
    let wrap = |out: &mut String, open: &str, close: &str| {
        out.push_str(open);
        doc.children(id).iter().for_each(|c| write(doc, *c, out));
        out.push_str(close);
    };
    let title = |t: &Option<String>| t.as_ref().map(|t| format!(" title=\"{}\"", escape(t))).unwrap_or_default();
    match doc.kind(id) {
        Kind::Document | Kind::Substitution { .. } => wrap(out, "", ""),
        Kind::Paragraph => wrap(out, "<p>", "</p>\n"),
        Kind::Heading { level, .. } => wrap(out, &format!("<h{level}>"), &format!("</h{level}>\n")),
        Kind::ThematicBreak => out.push_str("<hr>\n"),
        Kind::CodeBlock { info, value, .. } => {
            let info = unescape(info);
            let class = info.split_whitespace().next().map(|l| format!(" class=\"language-{}\"", escape(l)));
            out.push_str(&format!("<pre><code{}>{}</code></pre>\n", class.unwrap_or_default(), escape(value)));
        }
        Kind::Blockquote { .. } => wrap(out, "<blockquote>\n", "</blockquote>\n"),
        Kind::List { ordered, start, .. } => {
            let tag = if *ordered { "ol" } else { "ul" };
            let start = if *ordered && *start != 1 { format!(" start=\"{start}\"") } else { String::new() };
            wrap(out, &format!("<{tag}{start}>\n"), &format!("</{tag}>\n"));
        }
        Kind::ListItem { .. } => {
            let tight = doc.parent(id).is_none_or(|p| !matches!(doc.kind(p), Kind::List { tight: false, .. }));
            if !tight {
                return wrap(out, "<li>\n", "</li>\n");
            }
            out.push_str("<li>");
            let children = doc.children(id);
            for (i, child) in children.iter().enumerate() {
                if *doc.kind(*child) != Kind::Paragraph {
                    write(doc, *child, out);
                    continue;
                }
                doc.children(*child).iter().for_each(|c| write(doc, *c, out));
                if i + 1 < children.len() {
                    out.push('\n');
                }
            }
            out.push_str("</li>\n");
        }
        Kind::Table { .. } => {
            let header = |c: &&Id| matches!(doc.kind(**c), Kind::TableRow { header: true });
            let (head, body): (Vec<&Id>, Vec<&Id>) = doc.children(id).iter().partition(header);
            out.push_str("<table>\n");
            for (tag, rows) in [("thead", head), ("tbody", body)] {
                if !rows.is_empty() {
                    out.push_str(&format!("<{tag}>\n"));
                    rows.into_iter().for_each(|r| write(doc, *r, out));
                    out.push_str(&format!("</{tag}>\n"));
                }
            }
            out.push_str("</table>\n");
        }
        Kind::TableRow { .. } => wrap(out, "<tr>\n", "</tr>\n"),
        Kind::TableCell { header, align } => {
            let tag = if *header { "th" } else { "td" };
            let align = match align {
                Some(Align::Left) => " style=\"text-align:left\"",
                Some(Align::Center) => " style=\"text-align:center\"",
                Some(Align::Right) => " style=\"text-align:right\"",
                None => "",
            };
            wrap(out, &format!("<{tag}{align}>"), &format!("</{tag}>\n"));
        }
        Kind::LinkDefinition { .. } | Kind::Comment { .. } => {}
        Kind::Text { value, .. } => out.push_str(&escape(value)),
        Kind::TaskMarker { raw, .. } | Kind::AlertMarker { raw, .. } => out.push_str(&escape(raw)),
        Kind::Emphasis { .. } => wrap(out, "<em>", "</em>"),
        Kind::Strong { .. } => wrap(out, "<strong>", "</strong>"),
        Kind::Strike => wrap(out, "<s>", "</s>"),
        Kind::CodeSpan { value, .. } => out.push_str(&format!("<code>{}</code>", escape(value))),
        Kind::Link(link) => {
            wrap(out, &format!("<a href=\"{}\"{}>", escape(safe_url(&link.url)), title(&link.title)), "</a>");
        }
        Kind::Image { link, alt } => {
            let url = safe_url(&link.url);
            out.push_str(&format!("<img src=\"{}\" alt=\"{}\"{}>", escape(url), escape(alt), title(&link.title)));
        }
        Kind::HardBreak { .. } => out.push_str("<br>\n"),
        Kind::SoftBreak => out.push('\n'),
        Kind::Critic { mark: Mark::Highlight, .. } => wrap(out, "<mark>", "</mark>"),
        Kind::Critic { mark: Mark::Ins, .. } | Kind::SubNew => wrap(out, "<ins>", "</ins>"),
        Kind::Critic { mark: Mark::Del, .. } | Kind::SubOld => wrap(out, "<del>", "</del>"),
    }
}
