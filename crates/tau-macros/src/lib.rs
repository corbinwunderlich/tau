use proc_macro::TokenStream;
use syn::{DeriveInput, ItemMod, parse_macro_input};

mod derive_diagnostic;
mod derive_spanned;
mod natives;

#[proc_macro_derive(Spanned)]
pub fn derive_spanned(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    derive_spanned::expand(&input).into()
}

#[proc_macro_derive(Diagnostic, attributes(diag, span, label))]
pub fn derive_diagnostic(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    derive_diagnostic::expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_attribute]
pub fn natives(_: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemMod);

    natives::expand(&mut input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
