use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

mod derive_diagnostic;

#[proc_macro_derive(Diagnostic, attributes(diag, primary_span, label))]
pub fn derive_diagnostic(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    derive_diagnostic::expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
