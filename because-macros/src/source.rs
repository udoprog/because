use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::{Data, DeriveInput, Error, Field, Fields, Result, Type, Variant};

/// How a source is turned into something which implements `Error`.
#[derive(Clone, Copy)]
enum Kind {
    Error,
    Debug,
    Display,
}

pub(super) fn expand(input: DeriveInput) -> Result<TokenStream> {
    let ident = &input.ident;
    let error = Ident::new("error", Span::mixed_site());
    let source = Ident::new("source", Span::mixed_site());

    let Data::Enum(data) = &input.data else {
        return Err(Error::new_spanned(ident, "a source has to be an enum"));
    };

    let mut arms = Vec::new();
    let mut froms = Vec::new();
    let mut errors = None;

    for variant in &data.variants {
        let (ty, kind, from) = match parse(variant) {
            Ok(parsed) => parsed,
            Err(error) => {
                super::push_error(&mut errors, error);
                continue;
            }
        };

        let name = &variant.ident;

        arms.push(match kind {
            Kind::Error => quote!(Self::#name(#error) => #error,),
            Kind::Debug => {
                quote!(Self::#name(#error) => ::because::__private::DebugError::new(#error),)
            }
            Kind::Display => {
                quote!(Self::#name(#error) => ::because::__private::DisplayError::new(#error),)
            }
        });

        if from {
            froms.push(quote! {
                #[automatically_derived]
                impl ::core::convert::From<#ty> for #ident {
                    #[inline]
                    fn from(#error: #ty) -> Self {
                        Self::#name(#error)
                    }
                }
            });
        }
    }

    if let Some(error) = errors {
        return Err(error);
    }

    let body = if arms.is_empty() {
        quote!(match *self {})
    } else {
        quote!(match self { #(#arms)* })
    };

    Ok(quote! {
        #(#froms)*

        #[automatically_derived]
        impl ::because::__private::Source for #ident {
            #[inline]
            fn as_error(&self) -> &(dyn ::core::error::Error + 'static) {
                #body
            }
        }

        #[automatically_derived]
        impl ::because::__private::Store for #ident {
            type Source = Self;

            #[inline]
            fn store(#source: Self) -> Self {
                #source
            }

            #[inline]
            fn load(&self) -> &Self {
                self
            }
        }
    })
}

fn parse(variant: &Variant) -> Result<(&Type, Kind, bool)> {
    let field = match &variant.fields {
        Fields::Unnamed(fields) if fields.unnamed.len() == 1 => fields.unnamed.first(),
        _ => None,
    };

    let Some(Field { ty, .. }) = field else {
        return Err(Error::new_spanned(
            &variant.ident,
            "a source variant must have exactly one unnamed field",
        ));
    };

    let mut kind = None;
    let mut from = true;

    for attr in &variant.attrs {
        if !attr.path().is_ident("source") {
            continue;
        }

        attr.parse_nested_meta(|meta| {
            let new = if meta.path.is_ident("debug") {
                Kind::Debug
            } else if meta.path.is_ident("display") {
                Kind::Display
            } else if meta.path.is_ident("no_from") {
                from = false;
                return Ok(());
            } else {
                return Err(meta.error("expected one of `debug`, `display`, or `no_from`"));
            };

            if kind.replace(new).is_some() {
                return Err(meta.error("only one of `debug` and `display` can be used"));
            }

            Ok(())
        })?;
    }

    Ok((ty, kind.unwrap_or(Kind::Error), from))
}
