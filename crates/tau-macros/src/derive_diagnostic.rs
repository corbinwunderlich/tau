use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    Data, DataStruct, DeriveInput, Field, Fields, Ident, ImplGenerics, LitStr, TypeGenerics,
    Variant, WhereClause,
};

pub fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let args = Args::parse(input)?;

    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "Diagnostic can only be derived on structs",
        ));
    };

    let named_fields = get_named_fields(data)?;
    let spans = collect_spans(&named_fields);
    let labels = collect_labels(&named_fields)?;

    let target = Target {
        ident: &input.ident,
        generics: input.generics.split_for_impl(),
        fields: named_fields
            .into_iter()
            .filter(|field| spans.iter().all(|span| field.ident != span.ident))
            .collect(),
        spans: spans
            .into_iter()
            .filter_map(|field| field.ident.as_ref())
            .collect(),
        labels,
    };

    let constructor_impls = target.impl_constructors();
    let diagnostic_impl = target.impl_diagnostic(
        &args.severity,
        &args.code,
        &args.msg,
        args.note.as_ref(),
        args.help.as_ref(),
    );
    let unspanned_diagnostic_impl = target.impl_unspanned_diagnostic();

    let expanded = quote! {
        #constructor_impls
        #diagnostic_impl
        #unspanned_diagnostic_impl
    };

    Ok(expanded)
}

struct Args {
    severity: Variant,
    code: LitStr,
    msg: LitStr,
    note: Option<LitStr>,
    help: Option<LitStr>,
}

fn is_valid_code(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_lowercase() || c.is_numeric() || c == '_')
}

impl Args {
    fn parse(input: &DeriveInput) -> syn::Result<Self> {
        let mut severity: Option<Variant> = None;
        let mut code: Option<LitStr> = None;
        let mut msg: Option<LitStr> = None;
        let mut note: Option<LitStr> = None;
        let mut help: Option<LitStr> = None;

        for attr in input
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("diag"))
        {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("severity") {
                    severity = Some(meta.value()?.parse()?);

                    return Ok(());
                }

                if meta.path.is_ident("code") {
                    code = Some(meta.value()?.parse()?);

                    return Ok(());
                }

                if meta.path.is_ident("msg") {
                    msg = Some(meta.value()?.parse()?);

                    return Ok(());
                }

                if meta.path.is_ident("note") {
                    note = Some(meta.value()?.parse()?);

                    return Ok(());
                }

                if meta.path.is_ident("help") {
                    help = Some(meta.value()?.parse()?);

                    return Ok(());
                }

                Err(meta.error("unsupported property"))
            })?;
        }

        let Some(severity) = severity else {
            return Err(syn::Error::new_spanned(
                input,
                "severity field must be provided",
            ));
        };

        let Some(code) = code else {
            return Err(syn::Error::new_spanned(
                input,
                "code field must be provided",
            ));
        };

        if !is_valid_code(&code.value()) {
            return Err(syn::Error::new_spanned(
                input,
                "code field must only contain lowercase characters, digits, or underscores",
            ));
        }

        let Some(msg) = msg else {
            return Err(syn::Error::new_spanned(input, "msg field must be provided"));
        };

        Ok(Self {
            severity,
            code,
            msg,
            note,
            help,
        })
    }
}

fn get_named_fields(data: &DataStruct) -> syn::Result<Vec<&Field>> {
    match &data.fields {
        Fields::Named(fields) => Ok(fields.named.iter().collect()),
        fields => Err(syn::Error::new_spanned(
            fields,
            "anonymous fields are not allowed",
        )),
    }
}

fn collect_spans<'f>(fields: &[&'f Field]) -> Vec<&'f Field> {
    let mut spans: Vec<_> = fields
        .iter()
        .filter(|field| field.attrs.iter().any(|attr| attr.path().is_ident("span")))
        .copied()
        .collect();

    if spans.is_empty() {
        spans.extend(
            fields
                .iter()
                .find(|field| field.ident.as_ref().is_some_and(|ident| ident == "span"))
                .copied(),
        );
    }

    spans
}

fn collect_labels<'f>(fields: &[&'f Field]) -> syn::Result<Vec<(&'f Field, LitStr)>> {
    fields
        .iter()
        .copied()
        .filter_map(|field| {
            field
                .attrs
                .iter()
                .find(|attr| attr.path().is_ident("label"))
                .map(|attr| {
                    let label: LitStr = attr.parse_args()?;

                    Ok((field, label))
                })
        })
        .collect()
}

struct Target<'a> {
    ident: &'a Ident,
    generics: (ImplGenerics<'a>, TypeGenerics<'a>, Option<&'a WhereClause>),
    fields: Vec<&'a Field>,
    spans: Vec<&'a Ident>,
    labels: Vec<(&'a Field, LitStr)>,
}

impl Target<'_> {
    fn impl_constructors(&self) -> TokenStream {
        let Self {
            ident,
            generics,
            fields,
            spans,
            ..
        } = self;

        let (impl_generics, ty_generics, where_clause) = generics;

        let params: Vec<_> = fields
            .iter()
            .map(|field| {
                let (name, ty) = (&field.ident, &field.ty);

                quote! { #name: #ty }
            })
            .collect();

        let fields: Vec<_> = fields.iter().map(|field| field.ident.as_ref()).collect();

        let unspanned_constructors = if spans.len() == 1 {
            quote! {
                pub fn new(#(#params),*) -> Self {
                    Self::new_spanned(#(#fields,)* ::tau::source::Span::default())
                }

                pub fn new_in<'a>(#(#params,)* engine: &::tau::diagnostics::DiagnosticEngine<'a>) -> &'a mut dyn ::tau::diagnostics::UnspannedDiagnostic {
                    engine.create(Self::new(#(#fields),*))
                }
            }
        } else {
            TokenStream::new()
        };

        quote! {
            impl #impl_generics #ident #ty_generics #where_clause {
                #unspanned_constructors

                pub fn new_spanned(#(#params,)* #(#spans: ::tau::source::Span),*) -> Self {
                    Self { #(#fields,)* #(#spans),* }
                }

                pub fn new_spanned_in<'a>(#(#params,)* #(#spans: ::tau::source::Span,)* engine: &::tau::diagnostics::DiagnosticEngine<'a>) -> &'a dyn ::tau::diagnostics::Diagnostic {
                    engine.create_spanned(Self::new_spanned(#(#fields,)* #(#spans),*))
                }
            }
        }
    }

    fn impl_diagnostic(
        &self,
        severity: &Variant,
        code: &LitStr,
        msg: &LitStr,
        note: Option<&LitStr>,
        help: Option<&LitStr>,
    ) -> TokenStream {
        let Self {
            ident,
            generics,
            fields,
            spans,
            labels,
            ..
        } = self;

        let (impl_generics, ty_generics, where_clause) = generics;

        let fields: Vec<_> = fields.iter().map(|field| field.ident.as_ref()).collect();

        let labels: Vec<_> = labels
            .iter()
            .map(|(field, message)| {
                let field = field.ident.as_ref();

                quote! {
                    ::tau::diagnostics::Label {
                        span: self.#field,
                        message: #message
                    }
                }
            })
            .collect();

        let note = note.map_or_else(
            || quote! { ::core::option::Option::None },
            |note| {
                quote! { ::core::option::Option::Some(#note) }
            },
        );

        let help = help.map_or_else(
            || quote! { ::core::option::Option::None },
            |help| {
                quote! { ::core::option::Option::Some(#help) }
            },
        );

        quote! {
            const _: () = {
                struct Fmt<'a, T: ?::core::marker::Sized>(pub &'a T, pub &'a ::tau::lexer::pool::Pool<::tau::lexer::pool::Resolved<'a>>);

                impl<T: ::tau::diagnostics::DiagnosticFmt + ?::core::marker::Sized> ::core::fmt::Display for Fmt<'_, T> {
                    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        ::tau::diagnostics::DiagnosticFmt::fmt(self.0, self.1, f)
                    }
                }

                impl #impl_generics ::tau::diagnostics::Diagnostic for #ident #ty_generics #where_clause {
                    fn severity(&self) -> ::tau::diagnostics::Severity {
                        ::tau::diagnostics::Severity::#severity
                    }

                    fn code(&self) -> ::tau::diagnostics::Code {
                        ::tau::diagnostics::Code::new(#code)
                    }

                    fn spans(&self) -> ::alloc::borrow::Cow<'_, [::tau::source::Span]> {
                        let spans = &[#(self.#spans),*];

                        match spans as &[::tau::source::Span] {
                            [] => ::alloc::borrow::Cow::Borrowed(&[]),
                            spans => ::alloc::borrow::Cow::Owned(spans.to_vec())
                        }
                    }

                    fn msg(
                        &self,
                        pool: &::tau::lexer::pool::Pool<::tau::lexer::pool::Resolved>,
                    ) -> ::alloc::borrow::Cow<'static, ::core::primitive::str> {
                        #[allow(unused_variables)]
                        let Self { #(#fields,)* .. } = self;

                        #[allow(unused_variables)]
                        let (#(#fields),*) = (#(Fmt(#fields, pool)),*);

                        match ::core::format_args!(#msg).as_str() {
                            ::core::option::Option::Some(msg) => ::alloc::borrow::Cow::Borrowed(msg),
                            ::core::option::Option::None => ::alloc::borrow::Cow::Owned(::alloc::format!(#msg)),
                        }
                    }

                    fn labels(&self) -> ::alloc::vec::Vec<::tau::diagnostics::Label> {
                        ::alloc::vec![#(#labels),*]
                    }

                    fn note(&self) -> ::core::option::Option<&'static ::core::primitive::str> {
                        #note
                    }

                    fn help(&self) -> ::core::option::Option<&'static ::core::primitive::str> {
                        #help
                    }
                }
            };
        }
    }

    fn impl_unspanned_diagnostic(&self) -> TokenStream {
        let Self {
            ident,
            generics,
            spans,
            ..
        } = self;

        let (impl_generics, ty_generics, where_clause) = generics;

        let [span] = spans.as_slice() else {
            return TokenStream::new();
        };

        quote! {
            impl #impl_generics ::tau::diagnostics::UnspannedDiagnostic for #ident #ty_generics #where_clause {
                fn attach_span(&mut self, span: ::tau::source::Span) {
                    self.#span = span;
                }
            }
        }
    }
}
