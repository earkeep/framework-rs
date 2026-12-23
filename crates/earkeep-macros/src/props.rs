use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Error, Expr, Fields, Result, Token};

fn fields(item: &DeriveInput) -> Result<Vec<&syn::Field>> {
    if !item.generics.params.is_empty() {
        return Err(Error::new_spanned(&item.generics, "this cannot be generic"));
    }
    match &item.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => Ok(fields.named.iter().collect()),
            Fields::Unit => Ok(vec![]),
            Fields::Unnamed(f) => Err(Error::new_spanned(f, "the fields need names")),
        },
        _ => Err(Error::new_spanned(&item.ident, "expected a struct")),
    }
}

pub fn expand(item: DeriveInput) -> Result<TokenStream> {
    let rt = quote!(::earkeep_framework::__rt::container);
    let (name, vis) = (&item.ident, &item.vis);
    let (cells, builder) = (format_ident!("{name}Cells"), format_ident!("{name}Builder"));
    let hidden = format_ident!("__{}_required", name.to_string().to_lowercase());
    let fields = fields(&item)?;
    let (mut names, mut types, mut required, mut finish) = (vec![], vec![], vec![], vec![]);
    for field in fields {
        let ident = field.ident.as_ref().expect("named");
        let mut default: Option<Expr> = None;
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("prop")) {
            attr.parse_nested_meta(|meta| {
                if !meta.path.is_ident("default") {
                    return Err(meta.error("expected `default`"));
                }
                default = Some(if meta.input.peek(Token![=]) {
                    meta.value()?.parse()?
                } else {
                    syn::parse_quote!(::core::default::Default::default())
                });
                Ok(())
            })?;
        }
        finish.push(match &default {
            Some(value) => quote!(#ident: self.#ident.unwrap_or_else(|| #value)),
            None => quote!(#ident: self.#ident.expect("checked by the compiler")),
        });
        if default.is_none() {
            required.push(ident);
        }
        names.push(ident);
        types.push(&field.ty);
    }
    let params: Vec<_> = required.iter().map(|r| format_ident!("__{r}")).collect();
    let setters = names.iter().zip(&types).map(|(field, ty)| {
        // Marks the prop as there in the builder's type.
        let after = required.iter().zip(&params).map(|(r, p)| if r == field { quote!(#rt::Yes) } else { quote!(#p) });
        let rest = names.iter().filter(|n| *n != field);
        quote! {
            pub fn #field(self, value: #ty) -> #builder<#(#after),*> {
                #builder { #field: ::core::option::Option::Some(value), #(#rest: self.#rest,)* __given: ::core::marker::PhantomData }
            }
        }
    });
    Ok(quote! {
        #[doc(hidden)]
        #vis struct #cells { #(pub #names: #rt::Prop<#types>),* }
        #[allow(dead_code)]
        impl #cells {
            #(pub fn #names(&self) -> #types { self.#names.get() })*
        }
        impl #rt::PropSet for #name {
            type Cells = #cells;
            type Builder = #builder;
            fn into_cells(self) -> #cells {
                #cells { #(#names: #rt::Prop::new(self.#names)),* }
            }
            fn write(self, cells: &#cells) {
                #[allow(unused_imports)]
                use #rt::same::{ByPointer as _, ByValue as _, Never as _, Same};
                let _ = cells;
                #(if !cells.#names.with(|old| (&&&Same(old, &self.#names)).same()) { cells.#names.put(self.#names); })*
            }
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        #vis mod #hidden { #(pub struct #required;)* }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        #vis struct #builder<#(#params = #hidden::#required),*> {
            #(#names: ::core::option::Option<#types>,)*
            __given: ::core::marker::PhantomData<(#(#params,)*)>,
        }
        impl ::core::default::Default for #builder {
            fn default() -> Self {
                Self { #(#names: ::core::option::Option::None,)* __given: ::core::marker::PhantomData }
            }
        }
        #[allow(non_camel_case_types)]
        impl<#(#params),*> #builder<#(#params),*> {
            #(#setters)*
            pub fn build(self) -> #name where #(#params: #rt::Given),* {
                #name { #(#finish),* }
            }
        }
    })
}

pub fn expand_boundary(item: DeriveInput) -> Result<TokenStream> {
    let rt = quote!(::earkeep_framework::__rt::container);
    let name = &item.ident;
    let (mut names, mut types) = (vec![], vec![]);
    for field in fields(&item)? {
        let inside = match &field.ty {
            syn::Type::Path(p) => p.path.segments.last().filter(|s| s.ident == "Rc").and_then(|s| match &s.arguments {
                syn::PathArguments::AngleBracketed(args) => args.args.first().cloned(),
                _ => None,
            }),
            _ => None,
        };
        let Some(syn::GenericArgument::Type(ty)) = inside else {
            return Err(Error::new_spanned(&field.ty, "expected `Rc<…>`, such as `Rc<dyn Api>`"));
        };
        names.push(field.ident.as_ref().expect("named"));
        types.push(ty);
    }
    let text = name.to_string();
    Ok(quote! {
        impl #rt::Boundary for #name {
            fn into_store(self) -> ::std::rc::Rc<#rt::Store> {
                #rt::Store::root(#text, |entries| {
                    let _ = &entries;
                    #(entries.value::<#types>(self.#names);)*
                })
            }
        }
        #(impl #rt::Has<#types> for #name { type Props = #rt::Shared; })*
    })
}
