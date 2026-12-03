use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, LitStr, Variant, parse_macro_input};

#[proc_macro_derive(Diagnostic, attributes(diag, primary_span))]
pub fn derive_diagnostic(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let mut severity: Option<Variant> = None;
    let mut msg: Option<LitStr> = None;

    for attr in &input.attrs {
        if !attr.path().is_ident("diag") {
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

    let Some(severity) = severity else {
        return syn::Error::new_spanned(&input, "severity field must be provided")
            .to_compile_error()
            .into();
    };

    let Some(msg) = msg else {
        return syn::Error::new_spanned(&input, "msg field must be provided")
            .to_compile_error()
            .into();
    };

    let Data::Struct(data) = input.data else {
        return syn::Error::new_spanned(&input, "Diagnostic can only be derived on structs")
            .to_compile_error()
            .into();
    };

    let primary_span = &match data
        .fields
        .iter()
        .filter(|field| {
            field
                .attrs
                .iter()
                .any(|attr| attr.path().is_ident("primary_span"))
        })
        .collect::<Vec<_>>()
        .as_slice()
    {
        [span] => span,
        [_, ..] => {
            return syn::Error::new_spanned(&data.fields, "expected only one primary span")
                .to_compile_error()
                .into();
        }
        _ => {
            let Some(field) = data
                .fields
                .iter()
                .find(|field| field.ident.as_ref().is_some_and(|ident| ident == "span"))
            else {
                return syn::Error::new_spanned(&data.fields, "expected one primary span")
                    .to_compile_error()
                    .into();
            };

            field
        }
    }
    .ident;

    let fields: Vec<_> = match &data.fields {
        Fields::Named(f) => f
            .named
            .iter()
            .filter(|field| field.ident != *primary_span)
            .collect(),
        fields => {
            return syn::Error::new_spanned(fields, "anonymous fields are not allowed")
                .to_compile_error()
                .into();
        }
    };

    let new_params: Vec<_> = fields
        .iter()
        .map(|f| {
            let name = &f.ident;
            let ty = &f.ty;

            quote! { #name: #ty }
        })
        .collect();

    let field_names: Vec<_> = fields.iter().map(|f| &f.ident).collect();

    let expanded = quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            pub fn new(#(#new_params),*) -> Self {
                Self::new_spanned(#(#field_names,)* ::tau::source::Span::default())
            }

            pub fn new_spanned(#(#new_params,)* #primary_span: ::tau::source::Span) -> Self {
                Self { #(#field_names,)* #primary_span }
            }
        }

        impl #impl_generics ::core::fmt::Display for #ident #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #[allow(unused_variables)]
                let Self { #(#field_names,)* .. } = self;

                ::core::write!(f, #msg)
            }
        }

        impl #impl_generics ::tau::diagnostics::Diagnostic for #ident #ty_generics #where_clause {
            fn severity(&self) -> ::tau::diagnostics::Severity {
                ::tau::diagnostics::Severity::#severity
            }

            fn span(&self) -> ::tau::source::Span {
                self.#primary_span
            }
        }

        impl #impl_generics ::tau::diagnostics::UnspannedDiagnostic for #ident #ty_generics #where_clause {
            fn attach_span(&mut self, span: source::Span) -> () {
                self.#primary_span = span;
            }
        }
    };

    TokenStream::from(expanded)
}
