use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{
    Error, Ident, ItemFn, LitStr, Path, Result, Token, braced, bracketed,
    parse::{ParseStream, Parser},
    punctuated::Punctuated,
};

fn title_of(name: &Ident) -> String {
    let text = name.to_string().replace('_', " ");
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

pub fn expand(args: TokenStream, item: ItemFn) -> Result<TokenStream> {
    let rt = quote!(::earkeep_framework::__rt::stories);
    let name = &item.sig.ident;
    let (mut label, mut variant_of) = (LitStr::new(&title_of(name), name.span()), None);
    (|input: ParseStream| {
        while !input.is_empty() {
            let word: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            match &*word.to_string() {
                "label" => label = input.parse()?,
                "variant_of" => variant_of = Some(input.parse::<Ident>()?),
                _ => return Err(Error::new(word.span(), "expected `label = \"…\"` or `variant_of = …`")),
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(())
    })
    .parse2(args)?;
    let text = name.to_string();
    let variant = match &variant_of {
        Some(of) => {
            let of_text = of.to_string();
            // Uses the function too, so that a story that was renamed is noticed.
            quote!({ let _ = #of; ::core::option::Option::Some(#of_text) })
        }
        None => quote!(::core::option::Option::None),
    };
    Ok(quote! {
        #item
        #rt::inventory::submit! {
            #rt::Entry {
                module: ::core::module_path!(),
                name: #text,
                label: #label,
                variant_of: #variant,
                file: ::core::file!(),
                line: ::core::line!(),
                make: || #name().into(),
            }
        }
    })
}

pub fn expand_group(input: TokenStream) -> Result<TokenStream> {
    let rt = quote!(::earkeep_framework::__rt::stories);
    let (mut title, mut rows) = (None, Vec::new());
    (|input: ParseStream| {
        while !input.is_empty() {
            let word: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            match &*word.to_string() {
                "title" => title = Some(input.parse::<LitStr>()?),
                "rows" => {
                    let inside;
                    braced!(inside in input);
                    while !inside.is_empty() {
                        let label: LitStr = inside.parse()?;
                        inside.parse::<Token![:]>()?;
                        let names;
                        bracketed!(names in inside);
                        rows.push((label, Punctuated::<Ident, Token![,]>::parse_terminated(&names)?));
                        inside.parse::<Option<Token![,]>>()?;
                    }
                }
                _ => {
                    return Err(Error::new(word.span(), "expected `title: \"…\"` or `rows: { \"Label\": [a_story] }`"));
                }
            }
            input.parse::<Option<Token![,]>>()?;
        }
        Ok(())
    })
    .parse2(input)?;
    let title = title.ok_or_else(|| Error::new(Span::call_site(), "expected `title: \"Components/Todo list\"`"))?;
    let rows = rows.iter().map(|(label, stories)| {
        let names = stories.iter().map(|s| s.to_string());
        let stories = stories.iter();
        // Uses the functions too, so that a story that was renamed is noticed.
        quote!((#label, { #(let _ = #stories;)* &[#(#names),*] }))
    });
    Ok(quote! {
        #rt::inventory::submit! {
            #rt::Group { module: ::core::module_path!(), title: #title, rows: &[#(#rows),*] }
        }
    })
}

pub fn expand_test(args: TokenStream, item: ItemFn) -> Result<TokenStream> {
    let story: Path = syn::parse2(args).map_err(|e| Error::new(e.span(), "expected the name of a story"))?;
    let ItemFn { attrs, sig, block, .. } = &item;
    let name = &sig.ident;
    let Some(syn::FnArg::Typed(ui)) = sig.inputs.first() else {
        return Err(Error::new_spanned(sig, "expected `fn …(ui: Ui)`"));
    };
    Ok(quote! {
        #(#attrs)*
        #[test]
        fn #name() {
            ::earkeep_framework::testing::run_story(#story().into(), |#ui| #block)
        }
    })
}
