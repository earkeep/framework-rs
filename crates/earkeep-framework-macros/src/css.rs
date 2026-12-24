use std::{cell::RefCell, collections::BTreeMap};

use earkeep_framework_style::{Color, ColorToken, Decl, FamilyToken, LengthToken, ParseError, ToCode, token};
use proc_macro2::{Delimiter, Group, Ident, LineColumn, Span, TokenStream, TokenTree};
use quote::quote;
use syn::{Error, Result};

/// The style as text again, and which token each part of it came from.
#[derive(Default)]
struct Text {
    css: String,
    spans: Vec<(usize, Span)>,
    end: Option<LineColumn>,
    holes: Vec<TokenStream>,
    tokens: BTreeMap<String, Span>,
}

/// Stands for a hole until it is known what a hole may hold.
const HOLE: char = '\u{1}';

impl Text {
    fn push(&mut self, text: &str, span: Span, start: LineColumn, end: LineColumn) {
        if self.end.is_some_and(|before| before != start) {
            self.css.push(' ');
        }
        self.end = Some(end);
        self.spans.push((self.css.len(), span));
        self.css.push_str(text);
    }

    /// `frames`: inside `@keyframes`, where each brace starts a block.
    fn read(&mut self, tokens: TokenStream, frames: bool) {
        // `&` and `@` start something with a block; elsewhere braces are a hole.
        let (mut fresh, mut block, mut dollar) = (true, frames, false);
        let (mut at, mut keyframes) = (false, false);
        for token in tokens {
            let span = token.span();
            match token {
                TokenTree::Group(group) => {
                    let (open, close) = match group.delimiter() {
                        Delimiter::Parenthesis => ("(", ")"),
                        Delimiter::Bracket => ("[", "]"),
                        Delimiter::Brace if !block => {
                            self.holes.push(group.stream());
                            self.push(&HOLE.to_string(), span, span.start(), span.end());
                            continue;
                        }
                        Delimiter::Brace => ("{", "}"),
                        Delimiter::None => ("", ""),
                    };
                    let (a, b) = (group.span_open(), group.span_close());
                    self.push(open, a, a.start(), a.end());
                    let was_block = close == "}";
                    self.read(group.stream(), was_block && keyframes);
                    self.push(close, b, b.start(), b.end());
                    if was_block {
                        (fresh, block, keyframes) = (true, frames, false);
                    }
                    continue;
                }
                TokenTree::Punct(p) => {
                    if fresh && matches!(p.as_char(), '&' | '@') {
                        block = true;
                    }
                    at = p.as_char() == '@';
                    self.push(&p.as_char().to_string(), span, span.start(), span.end());
                    fresh = p.as_char() == ';';
                    dollar = p.as_char() == '$';
                    if fresh {
                        block = frames;
                    }
                    continue;
                }
                TokenTree::Literal(literal) => self.literal(&literal.to_string(), span),
                TokenTree::Ident(ident) => {
                    keyframes |= at && ident == "keyframes";
                    if dollar {
                        self.tokens.insert(ident.to_string(), span);
                    }
                    self.push(&ident.to_string(), span, span.start(), span.end());
                }
            }
            (fresh, dollar, at) = (false, false, false);
        }
    }

    fn literal(&mut self, text: &str, span: Span) {
        // Quoted only because Rust does not read `1em` or `#0ea5e9`.
        let inside = text.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
        let bare = inside.filter(|t| t.starts_with(|c: char| c == '#' || c.is_ascii_digit()));
        self.push(bare.unwrap_or(text), span, span.start(), span.end());
    }

    fn span_at(&self, at: usize) -> Span {
        self.spans.iter().rev().find(|(start, _)| *start <= at).map_or_else(Span::call_site, |(_, span)| *span)
    }
}

/// An app's own tokens are not known here, only that they are named. What kind each is follows
/// from where it stands; the compiler then checks that it is one.
fn parse(css: &str) -> std::result::Result<Vec<Decl>, ParseError> {
    let kinds: RefCell<BTreeMap<String, u8>> = RefCell::default();
    let find = |name: &str| {
        if let Some(known) = token::find(name) {
            return Some(known);
        }
        let kind = *kinds.borrow_mut().entry(name.to_owned()).or_default();
        let name: &'static str = Box::leak(name.to_owned().into_boxed_str());
        Some(match kind {
            0 => ColorToken { name, light: Color::BLACK, dark: Color::BLACK, derived: None }.into(),
            1 => LengthToken { name, px: 0.0 }.into(),
            _ => FamilyToken { name, families: "" }.into(),
        })
    };
    // Mostly the parser says what it wanted instead: ask it again with that.
    let mut first = earkeep_framework_style::parse(css, &find);
    while let Err(error) = &first {
        let Some((name, want)) = error.message.strip_prefix("`$").and_then(|m| m.split_once("` is not ")) else {
            break;
        };
        let kind = match want {
            "a length" => 1,
            "a font family" => 2,
            _ => break,
        };
        if kinds.borrow_mut().insert(name.to_owned(), kind) != Some(0) {
            break;
        }
        first = earkeep_framework_style::parse(css, &find);
    }
    let names: Vec<_> = kinds.borrow().keys().cloned().collect();
    if first.is_ok() || names.is_empty() || names.len() > 6 {
        return first;
    }
    for mut combination in 1..3_u32.pow(names.len() as u32) {
        for name in &names {
            kinds.borrow_mut().insert(name.clone(), (combination % 3) as u8);
            combination /= 3;
        }
        if let Ok(decls) = earkeep_framework_style::parse(css, &find) {
            return Ok(decls);
        }
    }
    first
}

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    let mut text = Text::default();
    text.read(input, false);
    // `$text-2` is three tokens to Rust; take the names from the text.
    let mut names = BTreeMap::new();
    for (at, _) in text.css.match_indices('$') {
        let name: String =
            text.css[at + 1..].chars().take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '_')).collect();
        names.insert(name.replace('-', "_"), text.span_at(at + 1));
    }
    let site = quote!(Site { file: ::core::file!(), line: ::core::line!(), column: ::core::column!() });
    let fail = |e: ParseError| Error::new(text.span_at(e.at), e.message);

    if text.holes.is_empty() {
        let decls = parse(&text.css).map_err(fail)?;
        let mut code = String::from("&[");
        for decl in &decls {
            decl.code(&mut code);
            code.push(',');
        }
        code.push(']');
        let code: TokenStream = code.parse().map_err(|e| Error::new(Span::call_site(), format!("{e}: {code}")))?;
        let code = respan(code, &names);
        return Ok(quote!({
            #[allow(unused_imports)]
            use ::earkeep_framework::__rt::style::css::*;
            // 180 degrees are not meant to be a constant's name.
            #[allow(clippy::approx_constant)]
            let decls: &'static [_] = #code;
            Style::fixed(decls, ::core::option::Option::Some(#site))
        }));
    }

    // Is there anything the holes could hold that makes sense?
    let tried = ["1", "1px", "#000", "50%", "1fr", "auto"].map(|value| parse(&text.css.replace(HOLE, value)));
    if tried.iter().all(|t| t.is_err()) {
        let [first, ..] = tried;
        return Err(fail(first.expect_err("all failed")));
    }
    let format = text.css.replace('{', "{{").replace('}', "}}").replace(HOLE, "{}");
    let holes = &text.holes;
    let finds = names.iter().map(|(name, span)| {
        let (ident, css) = (Ident::new(name, *span), name.replace('_', "-"));
        quote!(#css => ::core::option::Option::Some(::core::convert::Into::into(token::#ident)),)
    });
    Ok(quote!({
        let find = |name: &str| -> ::core::option::Option<::earkeep_framework::__rt::style::AnyToken> {
            match name { #(#finds)* _ => ::core::option::Option::None }
        };
        use ::earkeep_framework::__rt::style::css::Site;
        ::earkeep_framework::__rt::style::css::filled(&::std::format!(#format, #(#holes),*), #site, &find)
    }))
}

/// Points `token::accent` at the word in the style, so that an error about it does too.
fn respan(tokens: TokenStream, names: &BTreeMap<String, Span>) -> TokenStream {
    let mut before = [String::new(), String::new(), String::new()];
    tokens
        .into_iter()
        .map(|token| {
            let after_token = before[0] == "token" && before[1] == ":" && before[2] == ":";
            before.rotate_left(1);
            before[2] = token.to_string();
            match token {
                TokenTree::Ident(ident) if after_token => {
                    let span = names.get(&ident.to_string()).copied().unwrap_or(ident.span());
                    TokenTree::Ident(Ident::new(&ident.to_string(), span))
                }
                TokenTree::Group(group) => {
                    TokenTree::Group(Group::new(group.delimiter(), respan(group.stream(), names)))
                }
                other => other,
            }
        })
        .collect()
}
