use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, FnArg, GenericArgument, ImplItem, ImplItemFn, ItemImpl, PathArguments, Result, Type};

/// `P` of `Props<P>`.
pub fn props_of(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let last = path.path.segments.last().filter(|s| s.ident == "Props")?;
    let PathArguments::AngleBracketed(args) = &last.arguments else { return None };
    args.args.iter().find_map(|a| if let GenericArgument::Type(ty) = a { Some(ty) } else { None })
}

pub fn expand(item: ItemImpl) -> Result<TokenStream> {
    let rt = quote!(::earkeep_framework::__rt::container);
    let ty = &item.self_ty;
    if let Some((_, path, _)) = &item.trait_ {
        return Err(Error::new_spanned(path, "put `#[service]` on the `impl` block that has `new`"));
    }
    if !item.generics.params.is_empty() {
        return Err(Error::new_spanned(&item.generics, "a service is one type; it cannot be generic"));
    }
    let find = |name: &str| {
        item.items.iter().find_map(|i| match i {
            ImplItem::Fn(f) if f.sig.ident == name => Some(f),
            _ => None,
        })
    };
    let Some(new) = find("new") else {
        return Err(Error::new_spanned(ty, "a service needs `fn new(…) -> Self`; what it takes is what it depends on"));
    };
    let mut args = Vec::new();
    for arg in &new.sig.inputs {
        match arg {
            FnArg::Typed(arg) => args.push(&*arg.ty),
            FnArg::Receiver(this) => {
                return Err(Error::new_spanned(this, "`new` makes the service, so it has no `self`"));
            }
        }
    }
    let props = match args.iter().find_map(|a| props_of(a)) {
        Some(props) => quote!(#rt::PerView<#props>),
        None => quote!(#rt::Shared),
    };
    let start = find("start").map(|_| {
        quote! {
            fn start(self: ::std::rc::Rc<Self>, life: ::earkeep_framework::__rt::lifecycle::Life) {
                <#ty>::start(self, life);
            }
        }
    });
    Ok(quote! {
        #item
        impl #rt::Service for #ty {
            type Props = #props;
            fn build(cx: &#rt::Build) -> Self {
                let _ = cx;
                <#ty>::new(#(<#args as #rt::Inject>::inject(cx)),*)
            }
            #start
        }
        impl<S> #rt::BuildIn<S> for #ty where #(#args: #rt::InjectIn<S>),* {}
    })
}

pub fn expand_computed(mut item: ImplItemFn) -> Result<TokenStream> {
    let this = match item.sig.inputs.first() {
        Some(FnArg::Receiver(this)) if this.reference.is_some() && this.mutability.is_none() => this,
        _ => return Err(Error::new_spanned(&item.sig, "a computed getter takes `&self`")),
    };
    if item.sig.inputs.len() > 1 {
        return Err(Error::new_spanned(&item.sig.inputs, "a computed getter has one answer, so it takes no arguments"));
    }
    let _ = this;
    let body = &item.block;
    let body = crate::free::rename_self(quote!(#body));
    item.block = syn::parse_quote!({ ::earkeep_framework::__rt::reactive::computed(self, |__self| #body) });
    Ok(quote!(#item))
}
