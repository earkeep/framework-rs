use earkeep_framework_style::{Color, Length};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{
    Error, Ident, LitStr, Result, Token, Visibility, braced,
    ext::IdentExt,
    parenthesized,
    parse::{ParseStream, Parser},
};

/// Reads a value through the parser of styles, so that both know the same colours and lengths.
fn read<T>(
    property: &str,
    text: &str,
    span: Span,
    pick: impl Fn(earkeep_framework_style::Decl) -> Option<T>,
) -> Result<T> {
    let decls = earkeep_framework_style::parse(&format!("{property}: {text}"), &|_| None)
        .map_err(|e| Error::new(span, e.message))?;
    decls.into_iter().next().and_then(pick).ok_or_else(|| Error::new(span, "a token cannot refer to other tokens"))
}

fn color(text: &LitStr) -> Result<TokenStream> {
    use earkeep_framework_style::{Decl, Paint};
    let Color { r, g, b, a } = read("color", &text.value(), text.span(), |decl| match decl {
        Decl::Color(Paint::Fixed(color)) => Some(color),
        _ => None,
    })?;
    Ok(quote!(__style::Color { r: #r, g: #g, b: #b, a: #a }))
}

/// A name in CSS, `on-accent`, as the constant it is, `on_accent`.
fn reference(input: ParseStream) -> Result<Ident> {
    let first = Ident::parse_any(input)?;
    let mut name = first.to_string();
    while input.parse::<Option<Token![-]>>()?.is_some() {
        name.push('_');
        name.push_str(&if input.peek(syn::LitInt) {
            input.parse::<syn::LitInt>()?.to_string()
        } else {
            Ident::parse_any(input)?.to_string()
        });
    }
    Ok(Ident::new(&name, first.span()))
}

/// `mix(a, b 8%)`, `fade(a, 40%)`, `same(a)` or `tone(a, turn, chroma, 40 80)`. `8% 12%` is 8% in
/// the light and 12% in the dark, and `40 80` is tone 40 in the light and 80 in the dark. A chroma
/// with a `+` is the least one.
fn derived(word: &Ident, body: ParseStream) -> Result<TokenStream> {
    let expected = "expected `\"#rrggbb\"`, `light_dark(\"…\", \"…\")`, `same(a)`, `fade(a, 40%)`, `mix(a, b 8%)` or `tone(a, 0, 16, 90 30)`";
    if !["mix", "fade", "same", "tone"].contains(&&*word.to_string()) {
        return Err(Error::new(word.span(), expected));
    }
    let inside;
    parenthesized!(inside in body);
    let a = reference(&inside)?;
    if word == "same" {
        return Ok(quote!(__style::Derived::Same(#a)));
    }
    inside.parse::<Token![,]>()?;
    if word == "tone" {
        let number = |inside: ParseStream| {
            let number: syn::Lit = inside.parse()?;
            match &number {
                syn::Lit::Int(v) => v.base10_parse::<f32>(),
                syn::Lit::Float(v) => v.base10_parse::<f32>(),
                _ => Err(Error::new(number.span(), "expected a number")),
            }
        };
        let turn = number(&inside)?;
        inside.parse::<Token![,]>()?;
        let chroma = number(&inside)?;
        let at_least = inside.parse::<Option<Token![+]>>()?.is_some();
        inside.parse::<Token![,]>()?;
        let light = number(&inside)?;
        // A second one is for the dark.
        let dark = if inside.is_empty() { light } else { number(&inside)? };
        return Ok(quote!(__style::Derived::Tone {
            of: #a, turn: #turn, chroma: #chroma, at_least: #at_least, tone: [#light, #dark]
        }));
    }
    let b = if word == "mix" { Some(reference(&inside)?) } else { None };
    let part = |inside: ParseStream| {
        let part: syn::Lit = inside.parse()?;
        inside.parse::<Token![%]>()?;
        Ok(match &part {
            syn::Lit::Int(v) => v.base10_parse::<f32>()?,
            syn::Lit::Float(v) => v.base10_parse::<f32>()?,
            _ => return Err(Error::new(part.span(), "expected a percentage")),
        } / 100.0)
    };
    let light = part(&inside)?;
    // A second one is for the dark.
    let dark = if inside.is_empty() { light } else { part(&inside)? };
    Ok(match b {
        Some(b) => quote!(__style::Derived::Mix(#a, #b, [#light, #dark])),
        None => quote!(__style::Derived::Fade(#a, [#light, #dark])),
    })
}

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    (|input: ParseStream| {
        let docs = input.call(syn::Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
        // `pub token: other_crate::token { … }` starts from the tokens of another module.
        let base: Option<syn::Path> = match input.parse::<Option<Token![:]>>()? {
            Some(_) => Some(syn::Path::parse_mod_style(input)?),
            None => None,
        };
        let base = base.map_or_else(|| quote!(__style::token), |path| quote!(#path));
        let start = |which: &str| {
            let which = Ident::new(which, Span::call_site());
            quote!(__base::#which())
        };
        let (start_light, start_dark) = (start("light"), start("dark"));
        let body;
        braced!(body in input);
        let (mut consts, mut finds, mut light, mut dark, mut both) = (vec![], vec![], vec![], vec![], vec![]);
        while !body.is_empty() {
            let docs = body.call(syn::Attribute::parse_outer)?;
            let first = Ident::parse_any(&body)?;
            let mut css = first.to_string();
            while !body.peek(Token![:]) {
                body.parse::<Token![-]>()?;
                css.push('-');
                css.push_str(&if body.peek(syn::LitInt) {
                    body.parse::<syn::LitInt>()?.to_string()
                } else {
                    Ident::parse_any(&body)?.to_string()
                });
            }
            let ident = Ident::new(&css.replace('-', "_"), first.span());
            body.parse::<Token![:]>()?;
            let kind: Ident = body.parse()?;
            body.parse::<Token![=]>()?;
            let (ty, value) = match &*kind.to_string() {
                "color" => {
                    let (a, b) = if body.peek(LitStr) {
                        let one = color(&body.parse()?)?;
                        (one.clone(), one)
                    } else {
                        let word: Ident = body.parse()?;
                        if word != "light_dark" {
                            let from = derived(&word, &body)?;
                            both.push(quote!(.with_derived(#ident, #from)));
                            consts.push(quote! {
                                #(#docs)* pub const #ident: __style::ColorToken = __style::ColorToken {
                                    name: #css, light: __style::Color::TRANSPARENT, dark: __style::Color::TRANSPARENT,
                                    derived: ::core::option::Option::Some(&#from)
                                };
                            });
                            finds.push(quote!(#css => Some(__style::AnyToken::from(#ident)),));
                            if !body.is_empty() {
                                body.parse::<Token![,]>()?;
                            }
                            continue;
                        }
                        let pair;
                        parenthesized!(pair in body);
                        let a = color(&pair.parse()?)?;
                        pair.parse::<Token![,]>()?;
                        (a, color(&pair.parse()?)?)
                    };
                    light.push(quote!(.with_color(#ident, #ident.light)));
                    dark.push(quote!(.with_color(#ident, #ident.dark)));
                    (quote!(ColorToken), quote!(light: #a, dark: #b, derived: ::core::option::Option::None))
                }
                "length" => {
                    let literal: syn::Lit = body.parse()?;
                    let text = match &literal {
                        syn::Lit::Str(text) => text.value(),
                        other => quote!(#other).to_string(),
                    };
                    let px = read("width", &text, literal.span(), |decl| match decl {
                        earkeep_framework_style::Decl::Width(Length::Px(px)) => Some(px),
                        _ => None,
                    })?;
                    both.push(quote!(.with_length(#ident, #px)));
                    (quote!(LengthToken), quote!(px: #px))
                }
                "font" => {
                    let families: LitStr = body.parse()?;
                    both.push(quote!(.with_families(#ident, #families)));
                    (quote!(FamilyToken), quote!(families: #families))
                }
                _ => return Err(Error::new(kind.span(), "a token is a `color`, a `length` or a `font`")),
            };
            consts.push(quote!(#(#docs)* pub const #ident: __style::#ty = __style::#ty { name: #css, #value };));
            finds.push(quote!(#css => Some(__style::AnyToken::from(#ident)),));
            if !body.is_empty() {
                body.parse::<Token![,]>()?;
            }
        }
        Ok(quote! {
            #(#docs)*
            #[allow(non_upper_case_globals, dead_code)]
            #vis mod #name {
                use ::earkeep_framework::__rt::style as __style;
                #[allow(unused_imports)]
                use #base as __base;
                #[allow(unused_imports)]
                pub use #base::*;
                #(#consts)*
                /// A token by its CSS name.
                pub fn find(name: &str) -> Option<__style::AnyToken> {
                    match name { #(#finds)* _ => __base::find(name) }
                }
                pub fn light() -> __style::Theme {
                    #start_light #(#light)* #(#both)*
                }
                pub fn dark() -> __style::Theme {
                    #start_dark #(#dark)* #(#both)*
                }
            }
        })
    })
    .parse2(input)
}
