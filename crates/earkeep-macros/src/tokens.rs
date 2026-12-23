use earkeep_style::{Color, Length};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{
    Error, Ident, LitStr, Result, Token, Visibility, braced,
    ext::IdentExt,
    parenthesized,
    parse::{ParseStream, Parser},
};

/// Reads a value through the parser of styles, so that both know the same colours and lengths.
fn read<T>(property: &str, text: &str, span: Span, pick: impl Fn(earkeep_style::Decl) -> Option<T>) -> Result<T> {
    let decls =
        earkeep_style::parse(&format!("{property}: {text}"), &|_| None).map_err(|e| Error::new(span, e.message))?;
    decls.into_iter().next().and_then(pick).ok_or_else(|| Error::new(span, "a token cannot refer to other tokens"))
}

fn color(text: &LitStr) -> Result<TokenStream> {
    use earkeep_style::{Decl, Paint};
    let Color { r, g, b, a } = read("color", &text.value(), text.span(), |decl| match decl {
        Decl::Color(Paint::Fixed(color)) => Some(color),
        _ => None,
    })?;
    Ok(quote!(__style::Color { r: #r, g: #g, b: #b, a: #a }))
}

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    (|input: ParseStream| {
        let docs = input.call(syn::Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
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
                            return Err(Error::new(
                                word.span(),
                                "expected `\"#rrggbb\"` or `light_dark(\"…\", \"…\")`",
                            ));
                        }
                        let pair;
                        parenthesized!(pair in body);
                        let a = color(&pair.parse()?)?;
                        pair.parse::<Token![,]>()?;
                        (a, color(&pair.parse()?)?)
                    };
                    light.push(quote!(.with_color(#ident, #ident.light)));
                    dark.push(quote!(.with_color(#ident, #ident.dark)));
                    (quote!(ColorToken), quote!(light: #a, dark: #b))
                }
                "length" => {
                    let literal: syn::Lit = body.parse()?;
                    let text = match &literal {
                        syn::Lit::Str(text) => text.value(),
                        other => quote!(#other).to_string(),
                    };
                    let px = read("width", &text, literal.span(), |decl| match decl {
                        earkeep_style::Decl::Width(Length::Px(px)) => Some(px),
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
                pub use __style::token::*;
                #(#consts)*
                /// A token by its CSS name.
                pub fn find(name: &str) -> Option<__style::AnyToken> {
                    match name { #(#finds)* _ => __style::token::find(name) }
                }
                pub fn light() -> __style::Theme {
                    __style::Theme::light() #(#light)* #(#both)*
                }
                pub fn dark() -> __style::Theme {
                    __style::Theme::dark() #(#dark)* #(#both)*
                }
            }
        })
    })
    .parse2(input)
}
