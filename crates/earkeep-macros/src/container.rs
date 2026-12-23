use proc_macro2::{TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote};
use syn::{
    Error, Ident, Path, Result, Token, Type, Visibility, braced, bracketed,
    parse::{Parse, ParseStream},
};

struct Provide {
    service: Type,
    under: Option<Type>,
}
impl Parse for Provide {
    fn parse(input: ParseStream) -> Result<Self> {
        let service = input.parse()?;
        let under = if input.peek(Token![=>]) {
            input.parse::<Token![=>]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        Ok(Self { service, under })
    }
}
impl ToTokens for Provide {
    fn to_tokens(&self, out: &mut TokenStream) {
        let service = &self.service;
        out.extend(match &self.under {
            Some(under) => quote!(#service => #under),
            None => quote!(#service),
        });
    }
}

#[derive(Default)]
struct Lists {
    needs: Vec<Type>,
    include: Vec<Path>,
    provides: Vec<Provide>,
}
impl Parse for Lists {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut lists = Lists::default();
        while !input.is_empty() {
            let name: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            let list;
            bracketed!(list in input);
            match &*name.to_string() {
                "needs" => lists.needs.extend(list.parse_terminated(Type::parse, Token![,])?),
                "include" => lists.include.extend(list.parse_terminated(Path::parse_mod_style, Token![,])?),
                "provides" => lists.provides.extend(list.parse_terminated(Provide::parse, Token![,])?),
                _ => return Err(Error::new(name.span(), "expected `needs`, `include` or `provides`")),
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(lists)
    }
}

struct Input {
    docs: Vec<syn::Attribute>,
    vis: Visibility,
    name: Ident,
    lists: Lists,
}
impl Parse for Input {
    fn parse(input: ParseStream) -> Result<Self> {
        // What an included list adds comes first: `@add { … }`.
        let mut added = Vec::new();
        while input.peek(Token![@]) {
            input.parse::<Token![@]>()?;
            input.parse::<Ident>()?;
            let body;
            braced!(body in input);
            added.push(body.parse::<Lists>()?);
        }
        let docs = input.call(syn::Attribute::parse_outer)?;
        let (vis, name) = (input.parse()?, input.parse()?);
        let body;
        braced!(body in input);
        let mut lists: Lists = body.parse()?;
        for list in added {
            lists.provides.extend(list.provides);
        }
        Ok(Self { docs, vis, name, lists })
    }
}

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    let Input { docs, vis, name, mut lists } = syn::parse2(input)?;
    if !lists.include.is_empty() {
        // A list from elsewhere can only be read by the macro that holds it. It calls back here.
        let next = lists.include.remove(0);
        let Lists { needs, include, provides } = &lists;
        return Ok(quote! {
            #next! { #(#docs)* #vis #name { needs: [#(#needs),*], include: [#(#include),*], provides: [#(#provides),*] } }
        });
    }
    let rt = quote!(::earkeep_framework::__rt::container);
    let Lists { needs, provides, .. } = &lists;
    let mut entries = TokenStream::new();
    let mut has = TokenStream::new();
    for Provide { service, under } in provides {
        entries.extend(quote!(entries.service::<#service>();));
        let mut under_type = service;
        if let Some(under) = under {
            under_type = under;
            entries.extend(quote!(entries.alias::<#service, #under>(|service| service);));
        }
        has.extend(quote! {
            impl #rt::Has<#under_type> for #name { type Props = <#service as #rt::Service>::Props; }
        });
    }
    let services: Vec<_> = provides.iter().map(|p| &p.service).collect();
    Ok(quote! {
        #(#docs)*
        #vis struct #name;
        impl #rt::Container for #name {
            fn entries(entries: &mut #rt::Entries) {
                let _ = &entries;
                #entries
            }
        }
        #(impl #rt::Has<#needs> for #name { type Props = #rt::Shared; })*
        #has
        impl<S> #rt::OpensIn<S> for #name where #(S: #rt::Has<#needs>),* {}
        const _: fn() = || { #(#rt::assert_builds::<#services, #name>();)* };
    })
}

/// `crate::` in a list means the crate it is written in, wherever it is included.
fn from_crate(tokens: TokenStream) -> Result<TokenStream> {
    let mut out = TokenStream::new();
    for token in tokens {
        match token {
            TokenTree::Ident(ident) if ident == "crate" => {
                let dollar = TokenTree::Punct(proc_macro2::Punct::new('$', proc_macro2::Spacing::Alone));
                out.extend([dollar, TokenTree::Ident(ident)]);
            }
            TokenTree::Group(group) => {
                out.extend([TokenTree::Group(proc_macro2::Group::new(group.delimiter(), from_crate(group.stream())?))])
            }
            other => out.extend([other]),
        }
    }
    Ok(out)
}

fn check_path(ty: &Type) -> Result<()> {
    let path = match ty {
        Type::Path(path) => &path.path,
        Type::TraitObject(object) => match object.bounds.first() {
            Some(syn::TypeParamBound::Trait(bound)) => &bound.path,
            _ => return Ok(()),
        },
        _ => return Ok(()),
    };
    if path.leading_colon.is_some() || path.segments.first().is_some_and(|s| s.ident == "crate") {
        return Ok(());
    }
    let name = quote!(#path);
    Err(Error::new_spanned(path, format!("other crates read this list: write the whole path, `crate::…::{name}`")))
}

pub fn expand_services(input: TokenStream) -> Result<TokenStream> {
    let Input { docs, vis, name, lists } = syn::parse2(input)?;
    let Lists { needs, include, provides } = &lists;
    for ty in needs.iter().chain(provides.iter().flat_map(|p| std::iter::once(&p.service).chain(&p.under))) {
        check_path(ty)?;
    }
    if let Some(path) = include.first() {
        return Err(Error::new_spanned(path, "only a container can include lists"));
    }
    let hidden = format_ident!("__services_{}", name);
    let check = format_ident!("__{}_check", name);
    let listed = from_crate(quote!(provides: [#(#provides),*]))?;
    Ok(quote! {
        #[doc(hidden)]
        #[macro_export]
        macro_rules! #hidden {
            ($($container:tt)*) => {
                ::earkeep_framework::container! { @add { #listed } $($container)* }
            };
        }
        #(#docs)*
        #[doc(inline)]
        #vis use #hidden as #name;
        // Checked here too, so that a mistake shows up in this crate and not in one that uses it.
        #[allow(non_camel_case_types, non_snake_case, dead_code)]
        mod #check {
            ::earkeep_framework::container! { Check { needs: [#(#needs),*], provides: [#(#provides),*] } }
        }
    })
}
