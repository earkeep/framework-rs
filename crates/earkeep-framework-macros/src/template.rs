use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::{Error, Expr, Ident, Path, Result, spanned::Spanned, visit::Visit, visit_mut::VisitMut};

use crate::{
    free::{Free, OwnClosures, give},
    markup::{self, Attr, Node, Value, path_name},
};

/// Name, tag, and the attributes that only make sense there.
const ELEMENTS: &[(&str, &str, &[&str])] = &[
    ("box", "Box", &["autocapitalize", "autocorrect"]),
    ("text", "Text", &["caret", "selected"]),
    ("span", "Span", &[]),
    ("button", "Button", &["disabled"]),
    (
        "input",
        "Input",
        &[
            "disabled",
            "placeholder",
            "value",
            "bind",
            "readonly",
            "masked",
            "inputmode",
            "autocapitalize",
            "autocorrect",
        ],
    ),
    (
        "textarea",
        "TextArea",
        &["disabled", "placeholder", "value", "bind", "readonly", "inputmode", "autocapitalize", "autocorrect"],
    ),
    ("checkbox", "Checkbox", &["disabled", "checked", "bind"]),
    ("image", "Image", &["src"]),
    ("icon", "Icon", &["path", "viewbox", "stroke", "src"]),
    ("canvas", "Canvas", &["draw"]),
    ("form", "Form", &[]),
    ("layer", "Layer", &["modal"]),
    ("embed", "Embed", &["tree"]),
    ("webview", "WebView", &["page"]),
];
const EVERYWHERE: &[&str] = &[
    "style",
    "label",
    "role",
    "checked",
    "indeterminate",
    "expanded",
    "chosen",
    "level",
    "sort",
    "focusable",
    "autofocus",
    "shortcut",
    "decorative",
    "keepsplace",
    "ref",
    "range",
];
const EVENTS: &[(&str, &str)] = &[
    ("click", "Click"),
    ("dblclick", "DoubleClick"),
    ("contextmenu", "ContextMenu"),
    ("pointerdown", "PointerDown"),
    ("pointermove", "PointerMove"),
    ("pointerup", "PointerUp"),
    ("pointerenter", "PointerEnter"),
    ("pointerleave", "PointerLeave"),
    ("wheel", "Wheel"),
    ("keydown", "KeyDown"),
    ("keyup", "KeyUp"),
    ("input", "Input"),
    ("commit", "Commit"),
    ("change", "Change"),
    ("submit", "Submit"),
    ("focus", "Focus"),
    ("blur", "Blur"),
    ("dismiss", "Dismiss"),
    ("resize", "Resize"),
    ("transitionend", "TransitionEnd"),
    ("animationend", "AnimationEnd"),
];

fn rt() -> TokenStream {
    quote!(::earkeep_framework::__rt)
}

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    let nodes = markup::parse(input)?;
    let mut parts = nodes.iter().map(node).collect::<Result<Vec<_>>>()?;
    let rt = rt();
    Ok(match parts.len() {
        0 => quote!(#rt::view::Template::Empty),
        1 => parts.remove(0),
        _ => quote!(#rt::view::fragment([#(#parts),*])),
    })
}

fn node(node: &Node) -> Result<TokenStream> {
    let rt = rt();
    Ok(match node {
        Node::Text(text) => quote!(#rt::view::Template::Text(#rt::style::Str::Fixed(#text))),
        Node::Hole(expr) => {
            let (clones, expr) = Free::owned(expr);
            let body = quote_spanned!(expr.span()=> #rt::view::IntoTemplate::into_template(#expr));
            quote!({ #clones #rt::view::dynamic(move || #body) })
        }
        Node::Fragment(children) => {
            let children = children.iter().map(self::node).collect::<Result<Vec<_>>>()?;
            quote!(#rt::view::fragment([#(#children),*]))
        }
        Node::Element { name, attrs, children } => {
            let plain = name.get_ident().is_some_and(|i| i.to_string().starts_with(char::is_lowercase));
            if plain { element(name, attrs, children)? } else { component(name, attrs, children)? }
        }
    })
}

fn nearest<'a>(name: &str, all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let distance = |other: &str| {
        let (a, b): (Vec<char>, Vec<char>) = (name.chars().collect(), other.chars().collect());
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for i in 1..=a.len() {
            let mut before = std::mem::replace(&mut row[0], i);
            for j in 1..=b.len() {
                let cost = (before + usize::from(a[i - 1] != b[j - 1])).min(row[j] + 1).min(row[j - 1] + 1);
                before = std::mem::replace(&mut row[j], cost);
            }
        }
        row[b.len()]
    };
    all.map(|o| (distance(o), o)).min().filter(|(d, _)| *d <= 2).map(|(_, o)| o)
}

fn unknown<'a>(what: &str, name: &str, span: Span, all: impl Iterator<Item = &'a str> + Clone) -> Error {
    let hint = match nearest(name, all.clone()) {
        Some(near) => format!("; did you mean `{near}`?"),
        None => format!("; there are {}", all.collect::<Vec<_>>().join(", ")),
    };
    Error::new(span, format!("no {what} `{name}`{hint}"))
}

fn element(name: &Path, attrs: &[Attr], children: &[Node]) -> Result<TokenStream> {
    let rt = rt();
    let tag_name = path_name(name);
    let Some((_, tag, own)) = ELEMENTS.iter().find(|(n, ..)| *n == tag_name) else {
        return Err(unknown("element", &tag_name, name.span(), ELEMENTS.iter().map(|(n, ..)| *n)));
    };
    let has = |name: &str| attrs.iter().any(|a| a.name == name);
    // Known when compiling, so there is no reason to find out from a user.
    let unnamed = match &*tag_name {
        "button" => !has("label") && !children.iter().any(may_be_text),
        "input" | "textarea" => !has("label") && !has("placeholder"),
        "checkbox" | "webview" => !has("label"),
        "image" => !has("label") && !has("decorative"),
        _ => false,
    };
    if unnamed {
        return Err(Error::new(
            name.span(),
            format!(
                "this `{tag_name}` has no name for people who cannot see it: add `label=\"…\"`{}",
                if tag_name == "image" { ", or `decorative` if it says nothing" } else { "" }
            ),
        ));
    }
    if matches!(&*tag_name, "input" | "textarea" | "checkbox" | "image" | "icon" | "embed" | "canvas" | "webview")
        && !children.is_empty()
    {
        return Err(Error::new(name.span(), format!("`{tag_name}` has nothing inside: write `<{tag_name} … />`")));
    }

    let tag = Ident::new(tag, name.span());
    let line = quote_spanned!(name.span()=> ::core::line!());
    let mut out = quote!(#rt::view::el(#rt::tree::Tag::#tag).at(::core::file!(), #line));
    let mut seen: Vec<&str> = Vec::new();
    for attr in attrs {
        if attr.event.is_none() && seen.contains(&&*attr.name) {
            return Err(Error::new(attr.span, format!("`{}` is set twice", attr.name)));
        }
        seen.push(&attr.name);
        out.extend(attribute(attr, &tag_name, own)?);
    }
    for child in children {
        let child = node(child)?;
        out.extend(quote!(.child(#child)));
    }
    Ok(quote!(#rt::view::IntoTemplate::into_template(#out)))
}

/// A hole or a view may turn out to hold text.
fn may_be_text(node: &Node) -> bool {
    match node {
        Node::Text(_) | Node::Hole(_) => true,
        Node::Element { name, children, .. } => {
            children.iter().any(may_be_text)
                || !name.get_ident().is_some_and(|i| i.to_string().starts_with(char::is_lowercase))
        }
        Node::Fragment(children) => children.iter().any(may_be_text),
    }
}

fn attribute(attr: &Attr, tag: &str, own: &[&str]) -> Result<TokenStream> {
    let rt = rt();
    let Attr { name, span, event, value } = attr;
    if let Some((kind, modifiers)) = event {
        let Some((_, kind)) = EVENTS.iter().find(|(n, _)| n == kind) else {
            return Err(unknown("event", kind, *span, EVENTS.iter().map(|(n, _)| *n)));
        };
        let kind = Ident::new(kind, *span);
        let mut on = quote!(#rt::tree::On::new(#rt::tree::EventKind::#kind));
        for modifier in modifiers {
            let field = match &*modifier.to_string() {
                "stop" => "stop",
                "prevent" => "prevent",
                "capture" => "capture",
                "self" => "only_self",
                "window" => "window",
                other => {
                    let all = ["stop", "prevent", "capture", "self", "window"];
                    return Err(unknown("modifier", other, modifier.span(), all.into_iter()));
                }
            };
            let field = Ident::new(field, modifier.span());
            on = quote!(#rt::tree::On { #field: true, ..#on });
        }
        let Value::Expr(expr) = value else {
            return Err(Error::new(*span, "an event needs something to do: `on:click={vm.add}`"));
        };
        let call = event_handler(expr, &quote!(#rt::view::handler))?;
        return Ok(quote!(.on(#on, #call)));
    }
    if !own.contains(&&**name) && !EVERYWHERE.contains(&&**name) {
        if ELEMENTS.iter().any(|(.., a)| a.contains(&&**name)) {
            return Err(Error::new(*span, format!("`{tag}` does not take `{name}`")));
        }
        return Err(unknown("attribute", name, *span, EVERYWHERE.iter().chain(own).copied()));
    }
    let setter = Ident::new(if name == "ref" { "reference" } else { name }, *span);
    Ok(match (&**name, value) {
        ("ref" | "bind", Value::Expr(expr)) => quote!(.#setter(::core::clone::Clone::clone(&(#expr)))),
        ("ref" | "bind" | "style" | "src" | "tree" | "draw" | "page", Value::None | Value::Text(_)) => {
            return Err(Error::new(*span, format!("`{name}` takes `{{…}}`")));
        }
        ("role", Value::Text(text)) => {
            let role = text.value();
            if earkeep_framework_tree::Role::parse(&role).is_none() {
                return Err(Error::new(text.span(), format!("no role `{role}`; use the names of ARIA")));
            }
            quote!(.role(const { match #rt::tree::Role::parse(#text) { Some(role) => role, None => unreachable!() } }))
        }
        (_, Value::None) => quote!(.#setter(true)),
        (_, Value::Text(text)) if name == "value" => quote!(.#setter(#text)),
        (_, Value::Text(text)) => quote!(.#setter(#rt::style::Str::Fixed(#text))),
        (_, Value::Expr(expr)) => {
            let convert = if name == "style" { quote!(styles) } else { quote!(conv) };
            let (clones, expr) = Free::owned(expr);
            let body = quote_spanned!(expr.span()=> #rt::view::#convert(#expr));
            quote!(.#setter({ #clones #rt::view::live(move || #body) }))
        }
    })
}

/// `vm.add` calls the method; `self.key` calls it with the event; a closure gets the event.
fn event_handler(expr: &Expr, wrap: &TokenStream) -> Result<TokenStream> {
    let rt = rt();
    let (clones, renamed) = Free::clones(expr, |f| f.visit_expr(expr));
    Ok(match expr {
        Expr::Closure(closure) => {
            let mut closure = closure.clone();
            closure.capture.get_or_insert_default();
            let closure = crate::free::rename_self(quote!(#closure));
            quote!({ #clones #wrap(#closure) })
        }
        Expr::Field(field) => {
            let on_self = matches!(&*field.base, Expr::Path(p) if p.path.is_ident("self"));
            if on_self {
                quote!({ #clones #wrap(move |event| #renamed(event)) })
            } else {
                quote!({ #clones #wrap(move |_| #renamed()) })
            }
        }
        Expr::Path(_) | Expr::MethodCall(_) | Expr::Call(_) => {
            quote_spanned!(expr.span()=> #rt::view::IntoHandler::into_handler(#expr))
        }
        _ => {
            return Err(Error::new(expr.span(), "expected a method, `vm.add`, or a closure, `|_| vm.remove(id)`"));
        }
    })
}

fn component(name: &Path, attrs: &[Attr], children: &[Node]) -> Result<TokenStream> {
    let rt = rt();
    let mut setters = TokenStream::new();
    for attr in attrs {
        let setter = Ident::new(&attr.name, attr.span);
        let value = match (&attr.event, &attr.value) {
            (Some((_, modifiers)), _) if !modifiers.is_empty() => {
                return Err(Error::new(attr.span, "modifiers are for elements; a view's events do not bubble"));
            }
            (Some(_), Value::Expr(expr)) => match &**expr {
                Expr::Closure(_) | Expr::Field(_) => event_handler(expr, &quote!(#rt::view::Callback::new))?,
                _ => quote!(::core::clone::Clone::clone(&(#expr))),
            },
            (_, Value::None) => quote!(true),
            (_, Value::Text(text)) => quote!(#rt::view::conv(#text)),
            (_, Value::Expr(expr)) => {
                let mut inside = (**expr).clone();
                OwnClosures.visit_expr_mut(&mut inside);
                give(&mut inside);
                quote_spanned!(expr.span()=> #rt::view::conv(#inside))
            }
        };
        setters.extend(quote!(.#setter(#value)));
    }
    if !children.is_empty() {
        let mut free = Free::default();
        free.nodes(children);
        let inside = children.iter().map(node).collect::<Result<Vec<_>>>()?;
        let all = quote!(#rt::view::fragment([#(#inside),*]));
        let (clones, all) = Free::clones(&all, |f| f.nodes(children));
        setters.extend(quote!(.children({ #clones #rt::view::Children::new(move || #all) })));
    }
    let builder = format_ident!("Builder", span = name.span());
    let build = quote_spanned!(name.span()=> build());
    let made = quote! {{
        type #builder = <<#name as #rt::view::View>::Props as #rt::container::PropSet>::Builder;
        #rt::view::component::<#name>(<#builder as ::core::default::Default>::default() #setters .#build)
    }};
    // A part of its own, so that a prop that changes is all that is worked out again.
    let (clones, made) = Free::clones(&made, |f| {
        for attr in attrs {
            if let Value::Expr(expr) = &attr.value {
                f.visit_expr(expr);
            }
        }
        f.nodes(children);
    });
    Ok(quote!({ #clones #rt::view::dynamic(move || #made) }))
}

/// The views in a template, for checking what they need.
pub fn components(nodes: &[Node], out: &mut Vec<Path>) {
    for node in nodes {
        match node {
            Node::Text(_) => {}
            Node::Hole(expr) => components_in(quote!(#expr), out),
            Node::Fragment(children) => components(children, out),
            Node::Element { name, attrs, children } => {
                if !name.get_ident().is_some_and(|i| i.to_string().starts_with(char::is_lowercase)) {
                    out.push(name.clone());
                }
                for attr in attrs {
                    if let Value::Expr(expr) = &attr.value {
                        components_in(quote!(#expr), out);
                    }
                }
                components(children, out);
            }
        }
    }
}

/// Finds `template!` anywhere in some code.
pub fn components_in(tokens: TokenStream, out: &mut Vec<Path>) {
    use proc_macro2::TokenTree;
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (i, token) in tokens.iter().enumerate() {
        let TokenTree::Group(group) = token else { continue };
        let is_view = i >= 2
            && matches!(&tokens[i - 1], TokenTree::Punct(p) if p.as_char() == '!')
            && matches!(&tokens[i - 2], TokenTree::Ident(name) if name == "template");
        match markup::parse(group.stream()) {
            Ok(nodes) if is_view => components(&nodes, out),
            _ => components_in(group.stream(), out),
        }
    }
}
