use proc_macro::TokenStream;
use quote::quote;
use syn::DeriveInput;

pub fn expand(input: &DeriveInput) -> TokenStream {
    let DeriveInput {
        ident, generics, ..
    } = input;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let expanded = quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #[must_use]
            pub const fn spanned(self, span: ::tau::source::Span) -> ::tau::source::Spanned<Self> {
                ::tau::source::Spanned(self, span)
            }
        }
    };

    expanded.into()
}
