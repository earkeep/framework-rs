use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, GenericArgument, ItemTrait, PathArguments, Result, ReturnType, TraitItem, Type};

/// `T` of `Name<T>`.
fn inside<'a>(ty: &'a Type, name: &str) -> Option<&'a Type> {
    let Type::Path(path) = ty else { return None };
    let last = path.path.segments.last().filter(|s| s.ident == name)?;
    let PathArguments::AngleBracketed(args) = &last.arguments else { return None };
    args.args.iter().find_map(|a| if let GenericArgument::Type(ty) = a { Some(ty) } else { None })
}

pub fn expand(item: ItemTrait) -> Result<TokenStream> {
    let rt = quote!(::earkeep_framework::__rt::stories);
    let reactive = quote!(::earkeep_framework::__rt::reactive);
    let (name, vis) = (&item.ident, &item.vis);
    let text = name.to_string();
    let base = text.strip_suffix("ViewModel").or(text.strip_suffix("Vm")).unwrap_or(&text);
    let stub = format_ident!("{base}Stub");
    let (mut fields, mut defaults, mut methods) = (vec![], vec![], vec![]);
    for member in &item.items {
        let TraitItem::Fn(method) = member else { continue };
        if method.default.is_some() {
            continue;
        }
        let sig = &method.sig;
        let field = &sig.ident;
        let place = format!("{stub}.{field}");
        let args: Vec<_> = sig
            .inputs
            .iter()
            .filter_map(|a| if let FnArg::Typed(a) = a { Some((&a.pat, &a.ty)) } else { None })
            .collect();
        let owned = args.iter().all(|(_, ty)| !quote!(#ty).to_string().contains('&'));
        let (ty, default, body) = match &sig.output {
            ReturnType::Default => {
                let (pats, types): (Vec<_>, Vec<_>) = args.iter().cloned().unzip();
                if owned {
                    (
                        quote!(#rt::Command<(#(#types,)*)>),
                        quote!(::core::default::Default::default()),
                        quote!(self.#field.call((#(#pats,)*))),
                    )
                } else {
                    (
                        quote!(#rt::Command),
                        quote!(::core::default::Default::default()),
                        quote!({ #(let _ = #pats;)* self.#field.call(()) }),
                    )
                }
            }
            ReturnType::Type(_, ty) => {
                let ignore = args.iter().map(|(pat, _)| quote!(let _ = &#pat;));
                let ignore = quote!(#(#ignore)*);
                match &**ty {
                    // A cell that the view may write: hand out the cell itself.
                    Type::Reference(cell) if cell.lifetime.as_ref().is_none_or(|l| l.ident != "static") => {
                        let cell = &cell.elem;
                        (quote!(#cell), quote!(::core::default::Default::default()), quote!({ #ignore &self.#field }))
                    }
                    ty => match inside(ty, "Snapshot") {
                        Some(item) => (
                            quote!(#reactive::List<#item>),
                            quote!(#reactive::List::new([])),
                            quote!({ #ignore self.#field.snapshot() }),
                        ),
                        None => (
                            quote!(#rt::Given<#ty>),
                            quote!({
                                #[allow(unused_imports)]
                                use #rt::given::{Default as _, Unset as _};
                                (&&#rt::given::Of::<#ty>(::core::marker::PhantomData)).make(#place)
                            }),
                            quote!({ #ignore self.#field.get() }),
                        ),
                    },
                }
            }
        };
        fields.push(quote!(pub #field: #ty));
        defaults.push(quote!(#field: #default));
        methods.push(quote!(#sig { #body }));
    }
    let doc = format!("A [`{name}`] that says what it is told, for stories and tests. It counts the calls it gets.");
    Ok(quote! {
        #item
        #[doc = #doc]
        #[allow(dead_code)]
        #vis struct #stub { #(#fields),* }
        impl ::core::default::Default for #stub {
            fn default() -> Self { Self { #(#defaults),* } }
        }
        #[allow(unused_variables)]
        impl #name for #stub { #(#methods)* }
        impl #rt::StubOf<dyn #name> for #stub {
            fn into_vm(self: ::std::rc::Rc<Self>) -> ::std::rc::Rc<dyn #name> { self }
        }
    })
}
