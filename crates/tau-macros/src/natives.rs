use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, Ident, Item, ItemFn, ItemMod, Result, ReturnType, TypePath};

pub fn expand(input: &mut ItemMod) -> Result<TokenStream> {
    let args = Args::parse(input)?;
    let allocator = args
        .allocator
        .as_ref()
        .map_or_else(|| quote!(::tau::vm::Heap), |allocator| quote!(#allocator));

    let vis = &input.vis;
    let ident = format_ident!(
        "{}",
        input.ident.to_string().to_ascii_uppercase(),
        span = input.ident.span()
    );
    let Some((_, items)) = &mut input.content else {
        return Err(syn::Error::new_spanned(
            input,
            "natives can only be applied to inline modules",
        ));
    };

    let (natives, names): (Vec<_>, Vec<_>) = items
        .iter_mut()
        .filter_map(|item| match item {
            Item::Fn(function) => Some(wrap_function(&allocator, function)),
            _ => None,
        })
        .unzip();

    let natives: Vec<_> = natives.into_iter().collect::<Result<_>>()?;

    let expanded = quote! {
        #vis const #ident: ::tau::native::Natives<#allocator> = {
            #(#natives)*

            ::tau::native::Natives::<#allocator>::new(&[#(#names.func),*], &[#(#names.decl),*])
        };
    };

    Ok(expanded)
}

struct Args {
    allocator: Option<TypePath>,
}

impl Args {
    fn parse(input: &ItemMod) -> syn::Result<Self> {
        let mut allocator: Option<TypePath> = None;

        for attr in input
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("natives"))
        {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("allocator") {
                    allocator = Some(meta.value()?.parse()?);

                    return Ok(());
                }

                Err(meta.error("unsupported property"))
            })?;
        }

        Ok(Self { allocator })
    }
}

fn wrap_function<'t>(
    allocator: &'t TokenStream,
    function: &'t ItemFn,
) -> (syn::Result<TokenStream>, &'t Ident) {
    let name = &function.sig.ident;

    let types: Vec<_> = match function
        .sig
        .inputs
        .iter()
        .map(|arg| match arg {
            FnArg::Typed(arg) => Ok(arg.ty.as_ref()),
            FnArg::Receiver(receiver) => Err(syn::Error::new_spanned(
                receiver,
                "natives cannot take receivers as arguments",
            )),
        })
        .collect::<Result<_>>()
    {
        Ok(types) => types,
        Err(err) => return (Err(err), name),
    };

    let args: Vec<_> = (0..types.len()).map(|i| format_ident!("arg{i}")).collect();
    let ret = match &function.sig.output {
        ReturnType::Default => quote! { () },
        ReturnType::Type(_, ty) => quote! { #ty },
    };

    (
        Ok(quote! {
            #[allow(non_upper_case_globals)]
            const #name: ::tau::native::Native<#allocator> = {
                #function

                ::tau::native::Native {
                    decl: ::tau::native::NativeDeclaration {
                        name: ::core::stringify!(#name),
                        signature: ::tau::hir::FunctionSignature {
                            params: &[#(<#types as ::tau::native::Param>::TYPE),*],
                            ret: <#ret as ::tau::native::Return>::TYPE
                        },
                    },
                    func: |heap, args| {
                        let &[#(#args),*] = args else {
                            unreachable!("args were already checked by the analyzer");
                        };

                        ::tau::native::Return::into_value(#name(
                            #(<#types as ::tau::native::Param>::get(#args, heap)),*
                        ))
                    }
                }
            };
        }),
        name,
    )
}
