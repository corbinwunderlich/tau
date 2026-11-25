use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, LitStr, Variant, parse_macro_input};

#[proc_macro_derive(Diagnostic, attributes(diagnostic))]
pub fn derive_diagnostic(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let mut severity: Option<Variant> = None;
    let mut msg: Option<LitStr> = None;

    for attr in &input.attrs {
        if !attr.path().is_ident("diagnostic") {
            continue;
        }

        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("severity") {
                severity = Some(meta.value()?.parse()?);

                return Ok(());
            }

            if meta.path.is_ident("msg") {
                msg = Some(meta.value()?.parse()?);

                return Ok(());
            }

            Err(meta.error("unsupported property"))
        })
        .unwrap();
    }

    let severity = severity.expect("severity field must be provided");
    let msg = msg.expect("msg field must be provided");

    let fields: Vec<_> = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => f.named.iter().collect(),
            _ => panic!("not a named field"),
        },
        _ => panic!("not a struct"),
    };

    let new_params = fields.iter().map(|f| {
        let name = &f.ident;
        let ty = &f.ty;

        quote! { #name: #ty }
    });

    let field_names: Vec<_> = fields.iter().map(|f| &f.ident).collect();

    let expanded = quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            pub fn new(#(#new_params),*) -> Self {
                Self {
                    #(#field_names),*
                }
            }
        }

        impl #impl_generics ::core::fmt::Display for #ident #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #[allow(unused_variables)]
                let Self { #(#field_names),* } = self;

                ::core::write!(f, #msg)
            }
        }

        impl #impl_generics crate::diagnostics::Diagnostic for #ident #ty_generics #where_clause {
            fn severity(&self) -> crate::diagnostics::Severity {
                crate::diagnostics::Severity::#severity
            }

            fn span(&self) -> crate::source::Span {
                self.span
            }
        }

        impl #impl_generics ::core::convert::From<#ident #ty_generics #where_clause> for ::alloc::boxed::Box<dyn crate::diagnostics::Diagnostic> {
            fn from(diagnostic: #ident #ty_generics) -> Self {
                ::alloc::boxed::Box::new(diagnostic)
            }
        }
    };

    TokenStream::from(expanded)
}
