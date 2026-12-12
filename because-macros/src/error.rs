use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Error, Field, Fields, Ident, Meta, Result};

pub(super) fn expand(input: DeriveInput) -> Result<TokenStream> {
    let ident = &input.ident;

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(Error::new_spanned(ident, "an error must have named fields"));
            }
        },
        _ => return Err(Error::new_spanned(ident, "an error has to be a struct")),
    };

    for name in ["message", "source"] {
        super::misplaced(&input.attrs, name, "a field, not the struct")?;
    }

    let fields = fields.iter().collect::<Vec<_>>();
    let message = find(&fields, "message")?;
    let source = find(&fields, "source")?;

    let Some((message, message_ty)) = message else {
        return Err(Error::new_spanned(
            ident,
            "missing a field named `message` or marked with #[message]",
        ));
    };

    if let Some((source, _)) = source.filter(|&(source, _)| source == message) {
        return Err(Error::new_spanned(
            source,
            "the same field can't be both the message and the source",
        ));
    }

    let from = Ident::new("message", Span::mixed_site());

    let init = fields.iter().filter_map(|Field { ident, ty, .. }| {
        let field = ident.as_ref()?;
        let span = super::located_at(ty);

        Some(if field == message {
            quote!(#field: #from)
        } else if source.is_some_and(|(source, _)| field == source) {
            quote_spanned!(span=> #field: <#ty as ::because::__private::Slot>::empty())
        } else {
            quote_spanned!(span=> #field: <#ty as ::core::default::Default>::default())
        })
    });

    let debug = fields.iter().filter_map(|Field { ident, ty, .. }| {
        let field = ident.as_ref()?;
        let name = field.unraw().to_string();
        let span = super::located_at(ty);

        Some(if field == message {
            quote_spanned!(span=> .field(#name, &::because::__private::Quoted(&self.#field)))
        } else {
            quote_spanned!(span=> .field(#name, &self.#field))
        })
    });

    let because = source.map(|(source, source_ty)| {
        let param = type_param(quote!(#ident #message_ty #source_ty));
        let cause = Ident::new("cause", Span::mixed_site());
        let error = Ident::new("error", Span::mixed_site());

        quote! {
            #[automatically_derived]
            impl<#param> ::because::__private::Because<#param, #ident> for #message_ty
            where
                #source_ty: ::because::__private::Fill<#param>,
            {
                #[inline]
                fn because(self, #cause: #param) -> #ident {
                    let mut #error = <#ident as ::core::convert::From<#message_ty>>::from(self);
                    #error.#source = ::because::__private::Fill::fill(#cause);
                    #error
                }
            }
        }
    });

    let source_fn = source.map(|(source, source_ty)| {
        quote! {
            #[inline]
            fn source(&self) -> ::core::option::Option<&(dyn ::core::error::Error + 'static)> {
                <#source_ty as ::because::__private::Slot>::source(&self.#source)
            }
        }
    });

    let message_impl = quote_spanned! {super::located_at(message_ty)=>
        impl ::because::__private::Message for #message_ty {
            type Error = #ident;

            #[inline]
            fn into_error(self) -> #ident {
                <#ident as ::core::convert::From<#message_ty>>::from(self)
            }
        }
    };

    let name = ident.unraw().to_string();
    let f = Ident::new("f", Span::mixed_site());

    Ok(quote! {
        #[automatically_derived]
        #message_impl

        #because

        #[automatically_derived]
        impl ::core::convert::From<#message_ty> for #ident {
            #[inline]
            #[allow(deprecated)]
            fn from(#from: #message_ty) -> Self {
                Self { #(#init,)* }
            }
        }

        #[automatically_derived]
        impl ::core::fmt::Display for #ident {
            #[inline]
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                <#message_ty as ::core::fmt::Display>::fmt(&self.#message, #f)
            }
        }

        #[automatically_derived]
        impl ::core::fmt::Debug for #ident {
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #f.debug_struct(#name) #(#debug)* .finish()
            }
        }

        #[automatically_derived]
        impl ::core::error::Error for #ident {
            #source_fn
        }
    })
}

/// Find the field marked with the attribute `#[name]`, or else the one that is
/// called `name`.
fn find<'a>(fields: &[&'a Field], name: &str) -> Result<Option<(&'a Ident, &'a syn::Type)>> {
    let mut marked = None;

    for field in fields {
        for attr in &field.attrs {
            if !attr.path().is_ident(name) {
                continue;
            }

            if !matches!(attr.meta, Meta::Path(..)) {
                return Err(Error::new_spanned(
                    attr,
                    format!("#[{name}] doesn't take arguments on a field"),
                ));
            }

            if marked.replace(*field).is_some() {
                return Err(Error::new_spanned(
                    attr,
                    format!("only one #[{name}] attribute can be used"),
                ));
            }
        }
    }

    let field = marked.or_else(|| {
        fields
            .iter()
            .copied()
            .find(|field| field.ident.as_ref().is_some_and(|ident| ident == name))
    });

    Ok(field.and_then(|field| Some((field.ident.as_ref()?, &field.ty))))
}

/// A name for a type parameter which isn't used in `types`. Type parameters
/// aren't hygienic, not even with [`Span::mixed_site()`].
fn type_param(types: TokenStream) -> Ident {
    let types = types.to_string();
    let mut name = String::from("__E");

    while types.contains(&name) {
        name.push('_');
    }

    Ident::new(&name, Span::mixed_site())
}
