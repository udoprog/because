use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Field, Fields, Ident, Result};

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

    let rest = fields
        .iter()
        .flat_map(|field| &field.ident)
        .filter(|&field| field != message && source.is_none_or(|(source, _)| field != source))
        .collect::<Vec<_>>();

    let debug = fields.iter().flat_map(|field| &field.ident).map(|field| {
        let name = field.unraw().to_string();

        if field == message {
            quote!(.field(#name, &::because::__private::Quoted(&self.#field)))
        } else {
            quote!(.field(#name, &self.#field))
        }
    });

    let empty = source.map(|(source, _)| quote!(#source: ::because::__private::Slot::empty(),));

    let because = source.map(|(source, source_ty)| {
        let param = type_param(quote!(#ident #message_ty #source_ty));
        let error = Ident::new("error", Span::mixed_site());

        quote! {
            #[automatically_derived]
            impl<#param> ::because::__private::Because<#param> for #message_ty
            where
                <#source_ty as ::because::__private::Slot>::Source: ::core::convert::From<#param>,
            {
                #[inline]
                fn because(self, #error: #param) -> #ident {
                    #ident {
                        #message: self,
                        #source: ::because::__private::Slot::filled(::core::convert::From::from(#error)),
                        #(#rest: ::core::default::Default::default(),)*
                    }
                }
            }
        }
    });

    let source_fn = source.map(|(source, _)| {
        quote! {
            #[inline]
            fn source(&self) -> ::core::option::Option<&(dyn ::core::error::Error + 'static)> {
                ::because::__private::source(&self.#source)
            }
        }
    });

    let name = ident.unraw().to_string();
    let f = Ident::new("f", Span::mixed_site());
    let from = Ident::new("message", Span::mixed_site());

    Ok(quote! {
        #[automatically_derived]
        impl ::because::__private::Message for #message_ty {
            type Error = #ident;

            #[inline]
            fn into_error(self) -> #ident {
                #ident {
                    #message: self,
                    #empty
                    #(#rest: ::core::default::Default::default(),)*
                }
            }
        }

        #because

        #[automatically_derived]
        impl ::core::convert::From<#message_ty> for #ident {
            #[inline]
            fn from(#from: #message_ty) -> Self {
                ::because::__private::Message::into_error(#from)
            }
        }

        #[automatically_derived]
        impl ::core::fmt::Display for #ident {
            #[inline]
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.#message, #f)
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

            attr.meta.require_path_only()?;

            if marked.replace(*field).is_some() {
                return Err(Error::new(
                    attr.span(),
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
