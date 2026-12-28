//! What is between the braces of `template!`.

use proc_macro2::{Span, TokenStream};
use syn::{
    Expr, Ident, LitStr, Path, Result, Token, braced,
    ext::IdentExt,
    parse::{Parse, ParseStream, Parser},
    spanned::Spanned,
    token::Brace,
};

pub enum Node {
    Text(LitStr),
    Hole(Box<Expr>),
    Element { name: Path, attrs: Vec<Attr>, children: Vec<Node> },
    Fragment(Vec<Node>),
}

pub struct Attr {
    pub name: String,
    pub span: Span,
    /// For `on:click$stop`: `click`, and `stop`.
    pub event: Option<(String, Vec<Ident>)>,
    pub value: Value,
}

pub enum Value {
    /// The name alone, as in `<input readonly>`.
    None,
    Text(LitStr),
    Expr(Box<Expr>),
}

pub fn parse(tokens: TokenStream) -> Result<Vec<Node>> {
    (|input: ParseStream| {
        let mut nodes = Vec::new();
        while !input.is_empty() {
            nodes.push(input.parse()?);
        }
        Ok(nodes)
    })
    .parse2(tokens)
}

fn hole(input: ParseStream) -> Result<Box<Expr>> {
    let content;
    let brace = braced!(content in input);
    if content.is_empty() {
        return Err(syn::Error::new(brace.span.join(), "an empty hole"));
    }
    let expr = content.parse()?;
    if !content.is_empty() {
        return Err(content.error("a hole holds one expression"));
    }
    Ok(Box::new(expr))
}

/// `new-todo` and `type`, which are not Rust identifiers.
fn dashed(input: ParseStream) -> Result<(String, Span)> {
    let first = Ident::parse_any(input)?;
    let mut name = first.to_string();
    while input.peek(Token![-]) {
        input.parse::<Token![-]>()?;
        name.push('_');
        name.push_str(&Ident::parse_any(input)?.to_string());
    }
    Ok((name, first.span()))
}

impl Parse for Attr {
    fn parse(input: ParseStream) -> Result<Self> {
        let (mut name, span) = dashed(input)?;
        let mut event = None;
        if name == "on" && input.peek(Token![:]) {
            input.parse::<Token![:]>()?;
            let (kind, _) = dashed(input)?;
            let mut modifiers = Vec::new();
            while input.peek(Token![$]) {
                input.parse::<Token![$]>()?;
                modifiers.push(Ident::parse_any(input)?);
            }
            name = format!("on_{kind}");
            event = Some((kind, modifiers));
        }
        let mut value = Value::None;
        if input.peek(Token![=]) {
            input.parse::<Token![=]>()?;
            value = if input.peek(LitStr) {
                Value::Text(input.parse()?)
            } else if input.peek(Brace) {
                Value::Expr(hole(input)?)
            } else {
                return Err(input.error("expected `{…}` or a string"));
            };
        }
        Ok(Attr { name, span, event, value })
    }
}

impl Parse for Node {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(LitStr) {
            return Ok(Node::Text(input.parse()?));
        }
        if input.peek(Brace) {
            return Ok(Node::Hole(hole(input)?));
        }
        if !input.peek(Token![<]) {
            return Err(input.error("expected an element, a `{…}` hole, or text in quotes"));
        }
        let open: Token![<] = input.parse()?;
        if input.peek(Token![>]) {
            input.parse::<Token![>]>()?;
            let children = children(input, None, open.span)?;
            return Ok(Node::Fragment(children));
        }
        if input.peek(Token![/]) {
            return Err(syn::Error::new(open.span, "this closing tag has no opening one"));
        }
        // `box` and `input` are elements; `box` is also a reserved word.
        let name: Path = input.call(Path::parse_mod_style_any)?;
        let mut attrs = Vec::new();
        while !input.peek(Token![>]) && !input.peek(Token![/]) {
            if input.is_empty() {
                return Err(syn::Error::new(name.span(), "this tag is not finished: expected `>` or `/>`"));
            }
            attrs.push(input.parse()?);
        }
        let mut inside = Vec::new();
        if input.peek(Token![/]) {
            input.parse::<Token![/]>()?;
            input.parse::<Token![>]>()?;
        } else {
            input.parse::<Token![>]>()?;
            inside = children(input, Some(&name), name.span())?;
        }
        Ok(Node::Element { name, attrs, children: inside })
    }
}

trait ParseAny: Sized {
    fn parse_mod_style_any(input: ParseStream) -> Result<Self>;
}
impl ParseAny for Path {
    fn parse_mod_style_any(input: ParseStream) -> Result<Self> {
        let mut path = Path::from(Ident::parse_any(input)?);
        while input.peek(Token![::]) {
            input.parse::<Token![::]>()?;
            path.segments.push(Ident::parse_any(input)?.into());
        }
        Ok(path)
    }
}

pub fn path_name(path: &Path) -> String {
    path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::")
}

fn children(input: ParseStream, of: Option<&Path>, opened: Span) -> Result<Vec<Node>> {
    let name = of.map(path_name).unwrap_or_default();
    let mut nodes = Vec::new();
    loop {
        if input.is_empty() {
            return Err(syn::Error::new(opened, format!("`<{name}>` is never closed")));
        }
        if input.peek(Token![<]) && input.peek2(Token![/]) {
            input.parse::<Token![<]>()?;
            input.parse::<Token![/]>()?;
            let at = input.span();
            let closing =
                if input.peek(Token![>]) { String::new() } else { path_name(&Path::parse_mod_style_any(input)?) };
            if closing != name {
                return Err(syn::Error::new(at, format!("expected `</{name}>`, found `</{closing}>`")));
            }
            input.parse::<Token![>]>()?;
            return Ok(nodes);
        }
        nodes.push(input.parse()?);
    }
}
