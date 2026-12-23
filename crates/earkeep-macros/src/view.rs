use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{
    Error, FnArg, ImplItem, ItemImpl, Path, Result, Token, Type, parenthesized,
    parse::{Parse, ParseStream},
    parse_quote,
    spanned::Spanned,
};

use crate::{service::props_of, template::components_in};

#[derive(Default)]
pub struct Args {
    needs: Vec<Type>,
    container: Option<Path>,
}
impl Parse for Args {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut args = Args::default();
        while !input.is_empty() {
            let name: syn::Ident = input.parse()?;
            match &*name.to_string() {
                "needs" => {
                    let list;
                    parenthesized!(list in input);
                    args.needs.extend(list.parse_terminated(Type::parse, Token![,])?);
                }
                "container" => {
                    input.parse::<Token![=]>()?;
                    args.container = Some(input.parse()?);
                }
                _ => return Err(Error::new(name.span(), "expected `needs(…)` or `container = …`")),
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(args)
    }
}

/// Makes a method take exactly what the trait says, whatever the author left out.
fn complete(f: &mut syn::ImplItemFn, slots: &[(fn(&Type) -> bool, FnArg)]) -> Result<()> {
    let mut given: Vec<FnArg> = f.sig.inputs.iter().cloned().collect();
    if !matches!(given.first(), Some(FnArg::Receiver(_))) {
        return Err(Error::new_spanned(&f.sig, "expected `self: Rc<Self>`"));
    }
    let mut receiver: FnArg = parse_quote!(self: ::std::rc::Rc<Self>);
    if let (FnArg::Receiver(new), FnArg::Receiver(old)) = (&mut receiver, given.remove(0)) {
        new.self_token = old.self_token;
    }
    let mut inputs = vec![receiver];
    for (fits, absent) in slots {
        let at = given.iter().position(|a| matches!(a, FnArg::Typed(a) if fits(&a.ty)));
        inputs.push(at.map_or_else(|| absent.clone(), |i| given.remove(i)));
    }
    if let Some(extra) = given.first() {
        return Err(Error::new_spanned(
            extra,
            "a view does not get this; take `vm: Rc<Self::Vm>` or `props: Props<…>`",
        ));
    }
    f.sig.inputs = inputs.into_iter().collect();
    Ok(())
}

pub fn expand(mut args: Args, mut item: ItemImpl) -> Result<TokenStream> {
    let rt = quote!(::earkeep_framework::__rt::container);
    let ty = item.self_ty.clone();
    if item.trait_.is_none() {
        return Err(Error::new_spanned(&ty, "put `#[component]` on `impl View for …`"));
    }
    let mut children = Vec::new();
    components_in(quote!(#item), &mut children);

    let (mut vm, mut props) = (None, None);
    for member in &item.items {
        if let ImplItem::Type(t) = member {
            match &*t.ident.to_string() {
                "Vm" => vm = Some(t.ty.clone()),
                "Props" => props = Some(t.ty.clone()),
                _ => {}
            }
        }
    }
    let is_props = |ty: &Type| props_of(ty).is_some();
    let is_life = |ty: &Type| matches!(ty, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Life"));
    let is_vm = |ty: &Type| matches!(ty, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Rc"));
    let mut rendered = None;
    for member in &mut item.items {
        let ImplItem::Fn(f) = member else { continue };
        let no_vm: FnArg = parse_quote!(_: ::std::rc::Rc<Self::Vm>);
        match &*f.sig.ident.to_string() {
            "render" => {
                rendered = f.sig.inputs.iter().find_map(|a| match a {
                    FnArg::Typed(a) => props_of(&a.ty).cloned(),
                    _ => None,
                });
                complete(f, &[(is_vm, no_vm), (is_props, parse_quote!(_: #rt::Props<Self::Props>))])?;
            }
            "connected" => {
                let life = parse_quote!(_: ::earkeep_framework::__rt::lifecycle::Life);
                complete(f, &[(is_vm, no_vm), (is_life, life)])?;
            }
            _ => {}
        }
    }
    if vm.is_none() {
        item.items.push(parse_quote!(
            type Vm = ();
        ));
    }
    // `render(…, props: Props<ChipProps>)` says it already.
    let named = rendered.filter(|t| !quote!(#t).to_string().starts_with("Self"));
    if props.is_none() {
        let named = named.unwrap_or_else(|| parse_quote!(()));
        item.items.push(parse_quote!(type Props = #named;));
        props = Some(named);
    }
    if let Some(container) = &args.container {
        item.items.push(parse_quote! {
            fn open(
                store: &::std::rc::Rc<#rt::Store>,
                life: &::earkeep_framework::__rt::lifecycle::Life,
            ) -> ::std::rc::Rc<#rt::Store> {
                store.open::<#container>(life.child())
            }
        });
        if let Some(first) = args.needs.first() {
            return Err(Error::new_spanned(first, "the container says what is needed; leave out `needs`"));
        }
    }
    let props = props.expect("set above");
    let vm = vm.filter(|vm| !matches!(vm, Type::Tuple(t) if t.elems.is_empty()));

    // What this view's scope has: checked against the views inside when this crate compiles, and
    // against the scope around it wherever it is used.
    let mut checks = TokenStream::new();
    let (scope, mounts, fits);
    if let Some(container) = &args.container {
        scope = quote!(#container);
        mounts = quote!(#container: #rt::OpensIn<S>);
        fits = vm.as_ref().map(|vm| {
            quote_spanned!(vm.span()=> fn provides<S: #rt::Has<#vm>>() where S::Props: #rt::Fits<#props> {} provides::<#container>();)
        });
    } else {
        if let Some(vm) = &vm
            && !args.needs.iter().any(|n| quote!(#n).to_string() == quote!(#vm).to_string())
        {
            args.needs.push(vm.clone());
        }
        let needs = &args.needs;
        scope = quote!(Scope);
        checks.extend(quote! {
            #[allow(dead_code)]
            struct Scope;
            #(impl #rt::Has<#needs> for Scope { type Props = #rt::AnyProps; })*
        });
        let vm_fits = vm.as_ref().map(|vm| quote!(<S as #rt::Has<#vm>>::Props: #rt::Fits<#props>,));
        mounts = quote!(#(S: #rt::Has<#needs>,)* #vm_fits);
        fits = None;
    }
    let mounted = children.iter().map(|child| quote_spanned!(child.span()=> #rt::assert_mounts::<#child, #scope>();));
    Ok(quote! {
        #item
        impl<S> #rt::MountIn<S> for #ty where #mounts {}
        const _: () = {
            #checks
            const _: fn() = || { #fits #(#mounted)* };
        };
    })
}
