use std::mem;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, ItemFn, Result, ReturnType, Visibility};

pub fn expand(function: &mut ItemFn) -> Result<TokenStream> {
    let vis = mem::replace(&mut function.vis, Visibility::Inherited);
    let name = &function.sig.ident;

    let types: Vec<_> = function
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
        .collect::<Result<_>>()?;

    let args: Vec<_> = (0..types.len()).map(|i| format_ident!("arg{i}")).collect();
    let ret = match &function.sig.output {
        ReturnType::Default => quote! { () },
        ReturnType::Type(_, ty) => quote! { #ty },
    };

    Ok(quote! {
        #[allow(non_upper_case_globals)]
        #vis const fn #name<A: ::tau::mem::Allocator>() -> ::tau::native::Native<A> {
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
        }
    })
}
