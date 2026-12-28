//! Which variables around a hole it uses. A hole becomes a closure that lives on its own, so it
//! gets a clone of each.

use std::collections::BTreeMap;

use proc_macro2::{Group, Ident, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{
    Expr, Pat,
    parse::Parser,
    punctuated::Punctuated,
    visit::{self, Visit},
    visit_mut::{self, VisitMut},
};

use crate::markup::{Attr, Node, Value};

#[derive(Default)]
pub struct Free {
    found: BTreeMap<String, Ident>,
    scopes: Vec<Vec<String>>,
}

impl Free {
    /// `let x = x.clone();` for each variable the expression uses.
    pub fn clones(expr: &impl ToTokens, visit: impl FnOnce(&mut Free)) -> (TokenStream, TokenStream) {
        let mut free = Free::default();
        visit(&mut free);
        let mut lets = TokenStream::new();
        for ident in free.found.values() {
            if ident == "self" {
                let this = Ident::new("__self", ident.span());
                lets.extend(quote!(let #this = ::core::clone::Clone::clone(&#ident);));
            } else {
                lets.extend(quote!(let #ident = ::core::clone::Clone::clone(&#ident);));
            }
        }
        (lets, rename_self(expr.to_token_stream()))
    }

    /// The same for an expression that a hole gives away. One that is only a variable is cloned
    /// again each time, since the hole runs more than once.
    pub fn owned(expr: &Expr) -> (TokenStream, TokenStream) {
        let mut inside = expr.clone();
        OwnClosures.visit_expr_mut(&mut inside);
        give(&mut inside);
        Self::clones(&inside, |f| f.visit_expr(expr))
    }

    fn uses(&mut self, ident: &Ident) {
        let name = ident.to_string();
        let local = name == "self"
            || name.starts_with(|c: char| c.is_lowercase() || c == '_') && !matches!(&*name, "crate" | "super" | "_");
        if local && !self.scopes.iter().flatten().any(|bound| *bound == name) {
            self.found.entry(name).or_insert_with(|| ident.clone());
        }
    }

    fn bind(&mut self, pat: &Pat) {
        struct Names<'a>(&'a mut Vec<String>);
        impl Visit<'_> for Names<'_> {
            fn visit_pat_ident(&mut self, p: &syn::PatIdent) {
                self.0.push(p.ident.to_string());
                visit::visit_pat_ident(self, p);
            }
            fn visit_expr(&mut self, _: &Expr) {}
        }
        if self.scopes.is_empty() {
            self.scopes.push(vec![]);
        }
        Names(self.scopes.last_mut().expect("just made")).visit_pat(pat);
    }

    fn scope(&mut self, f: impl FnOnce(&mut Self)) {
        self.scopes.push(vec![]);
        f(self);
        self.scopes.pop();
    }

    pub fn nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            match node {
                Node::Text(_) => {}
                Node::Hole(expr) => self.visit_expr(expr),
                Node::Element { attrs, children, .. } => {
                    for Attr { value, .. } in attrs {
                        if let Value::Expr(expr) = value {
                            self.visit_expr(expr);
                        }
                    }
                    self.nodes(children);
                }
                Node::Fragment(children) => self.nodes(children),
            }
        }
    }
}

impl Visit<'_> for Free {
    fn visit_expr_path(&mut self, e: &syn::ExprPath) {
        if let (None, Some(ident)) = (&e.qself, e.path.get_ident()) {
            self.uses(ident);
        }
    }
    fn visit_expr_call(&mut self, e: &syn::ExprCall) {
        // A lone name that is called may be a function, which cannot be cloned by name if it is
        // generic; a closure in a variable is found where it is defined.
        match &*e.func {
            Expr::Path(path) if path.path.get_ident().is_some_and(|i| self.is_function(i)) => {}
            func => self.visit_expr(func),
        }
        e.args.iter().for_each(|a| self.visit_expr(a));
    }
    fn visit_expr_closure(&mut self, e: &syn::ExprClosure) {
        self.scope(|s| {
            e.inputs.iter().for_each(|p| s.bind(p));
            s.visit_expr(&e.body);
        });
    }
    fn visit_block(&mut self, b: &syn::Block) {
        self.scope(|s| visit::visit_block(s, b));
    }
    fn visit_local(&mut self, l: &syn::Local) {
        if let Some(init) = &l.init {
            self.visit_expr(&init.expr);
            if let Some((_, other)) = &init.diverge {
                self.visit_expr(other);
            }
        }
        self.bind(&l.pat);
    }
    fn visit_arm(&mut self, a: &syn::Arm) {
        self.scope(|s| {
            s.bind(&a.pat);
            if let Some((_, guard)) = &a.guard {
                s.visit_expr(guard);
            }
            s.visit_expr(&a.body);
        });
    }
    fn visit_expr_let(&mut self, e: &syn::ExprLet) {
        self.visit_expr(&e.expr);
        self.bind(&e.pat);
    }
    fn visit_expr_if(&mut self, e: &syn::ExprIf) {
        self.scope(|s| {
            s.visit_expr(&e.cond);
            s.visit_block(&e.then_branch);
        });
        if let Some((_, other)) = &e.else_branch {
            self.visit_expr(other);
        }
    }
    fn visit_expr_while(&mut self, e: &syn::ExprWhile) {
        self.scope(|s| visit::visit_expr_while(s, e));
    }
    fn visit_expr_for_loop(&mut self, e: &syn::ExprForLoop) {
        self.visit_expr(&e.expr);
        self.scope(|s| {
            s.bind(&e.pat);
            s.visit_block(&e.body);
        });
    }
    fn visit_field_value(&mut self, f: &syn::FieldValue) {
        self.visit_expr(&f.expr);
    }
    fn visit_item(&mut self, _: &syn::Item) {}
    fn visit_macro(&mut self, m: &syn::Macro) {
        let name = m.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        if name == "template" {
            if let Ok(nodes) = crate::markup::parse(m.tokens.clone()) {
                self.nodes(&nodes);
            }
            return;
        }
        if name == "css" {
            return self.css_holes(m.tokens.clone());
        }
        let args = Punctuated::<Expr, syn::Token![,]>::parse_terminated.parse2(m.tokens.clone());
        match args {
            Ok(args) => {
                for (i, arg) in args.iter().enumerate() {
                    match arg {
                        // `name = value` in `format!`.
                        Expr::Assign(named) => self.visit_expr(&named.right),
                        Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) if i < 2 => self.inline_args(text),
                        arg => self.visit_expr(arg),
                    }
                }
            }
            // `matches!(value, pattern)` and the like: at least what comes first.
            Err(_) => {
                let first: TokenStream = m
                    .tokens
                    .clone()
                    .into_iter()
                    .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
                    .collect();
                if let Ok(first) = syn::parse2::<Expr>(first) {
                    self.visit_expr(&first);
                }
            }
        }
    }
}

impl Free {
    fn is_function(&self, ident: &Ident) -> bool {
        !self.found.contains_key(&ident.to_string())
    }

    /// The expressions in `css! { width: {w}px; &:hover { width: {wide}px; } }`.
    fn css_holes(&mut self, tokens: TokenStream) {
        for token in tokens {
            let TokenTree::Group(group) = token else { continue };
            // A block of declarations is no expression, but may have holes of its own.
            match syn::parse2::<Expr>(group.stream()) {
                Ok(hole) if group.delimiter() == proc_macro2::Delimiter::Brace => self.visit_expr(&hole),
                _ => self.css_holes(group.stream()),
            }
        }
    }

    /// The names in `"{count} left"`.
    fn inline_args(&mut self, text: &syn::LitStr) {
        let value = text.value().replace("{{", "").replace("}}", "");
        for part in value.split('{').skip(1) {
            let name: String = part.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if !name.is_empty() && !name.starts_with(|c: char| c.is_numeric()) {
                self.uses(&Ident::new(&name, text.span()));
            }
        }
    }
}

/// A closure in a hole that draws something, as in `repeat`, outlives the hole and runs many
/// times. It gets clones of its own, so that nobody has to write `move` or clone by hand. Other
/// closures, such as those of iterators, stay as they are.
pub struct OwnClosures;
impl VisitMut for OwnClosures {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        visit_mut::visit_expr_mut(self, expr);
        let Expr::Closure(closure) = expr else { return };
        if closure.capture.is_none() && !draws(closure.body.to_token_stream()) {
            return;
        }
        let mut free = Free::default();
        free.visit_expr_closure(closure);
        // `self` is renamed further out, before Rust sees this; only the names count here.
        let names = free.found.values();
        closure.capture.get_or_insert_default();
        *expr = syn::parse_quote!({
            #(let #names = ::core::clone::Clone::clone(&#names);)*
            #closure
        });
    }
}

fn draws(tokens: TokenStream) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => ident == "template",
        TokenTree::Group(group) => draws(group.stream()),
        _ => false,
    })
}

/// What a hole gives away: variables in it are cloned, also in a list, as in `style={[ROW, own]}`.
pub fn give(expr: &mut Expr) {
    match expr {
        Expr::Path(path) if path.path.get_ident().is_some_and(|i| i.to_string().starts_with(char::is_lowercase)) => {
            *expr = syn::parse_quote_spanned!(syn::spanned::Spanned::span(path)=> ::earkeep_framework::__rt::view::again(&#path));
        }
        // Every length is an `f32`, and Rust would not guess that for much longer.
        Expr::Lit(lit) => {
            if let syn::Lit::Float(float) = &lit.lit
                && float.suffix().is_empty()
            {
                lit.lit = syn::Lit::Float(syn::LitFloat::new(&format!("{}_f32", float.base10_digits()), float.span()));
            }
        }
        Expr::Array(list) => list.elems.iter_mut().for_each(give),
        Expr::Tuple(list) => list.elems.iter_mut().for_each(give),
        _ => {}
    }
}

/// `self` cannot be bound to a clone, so it gets another name.
pub fn rename_self(tokens: TokenStream) -> TokenStream {
    tokens
        .into_iter()
        .map(|token| match token {
            TokenTree::Ident(ident) if ident == "self" => TokenTree::Ident(Ident::new("__self", ident.span())),
            TokenTree::Group(group) => {
                let mut renamed = Group::new(group.delimiter(), rename_self(group.stream()));
                renamed.set_span(group.span());
                TokenTree::Group(renamed)
            }
            other => other,
        })
        .collect()
}
