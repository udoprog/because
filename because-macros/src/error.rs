use std::ptr;

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Fields, Ident, Meta, Type};

use super::{ContextError, Ctxt, private};

struct Model<'a> {
    ident: &'a Ident,
    fields: Vec<Field<'a>>,
    message: &'a syn::Field,
    source: Option<&'a syn::Field>,
}

struct Field<'a> {
    name: &'a Ident,
    ty: &'a Type,
    role: Role,
}

enum Role {
    Message,
    Source,
    Other,
}

pub(super) fn expand(
    cx: &Ctxt,
    input: &DeriveInput,
    tokens: &mut TokenStream,
) -> Result<(), ContextError> {
    let model = parse(cx, input)?;
    cx.check()?;

    let Model {
        ident,
        fields,
        message,
        source,
    } = model;

    let (message, message_ty) = (&message.ident, &message.ty);
    let source = source.map(|source| (&source.ident, &source.ty));

    let from = Ident::new("message", Span::mixed_site());

    let init = fields.iter().map(|field| {
        let Field { name, ty, role } = field;
        let span = super::located_at(ty);

        match role {
            Role::Message => quote!(#name: #from),
            Role::Source => {
                quote_spanned!(span=> #name: <#ty as ::because::#private::Slot>::empty())
            }
            Role::Other => {
                quote_spanned!(span=> #name: <#ty as ::core::default::Default>::default())
            }
        }
    });

    let debug = fields.iter().map(|field| {
        let Field { name, ty, role } = field;
        let string = name.unraw().to_string();
        let span = super::located_at(ty);

        match role {
            Role::Message => {
                quote_spanned!(span=> .field(#string, &::because::#private::Quoted(&self.#name)))
            }
            Role::Source | Role::Other => quote_spanned!(span=> .field(#string, &self.#name)),
        }
    });

    let because = source.map(|(source, source_ty)| {
        let param = type_param(quote!(#ident #message_ty #source_ty));
        let cause = Ident::new("cause", Span::mixed_site());
        let error = Ident::new("error", Span::mixed_site());

        quote! {
            #[automatically_derived]
            impl<#param> ::because::#private::Because<#param, #ident> for #message_ty
            where
                #source_ty: ::because::#private::Fill<#param>,
            {
                #[inline]
                fn because(self, #cause: #param) -> #ident {
                    let mut #error = <#ident as ::core::convert::From<#message_ty>>::from(self);
                    #error.#source = ::because::#private::Fill::fill(#cause);
                    #error
                }
            }
        }
    });

    let source_fn = source.map(|(source, source_ty)| {
        quote! {
            #[inline]
            fn source(&self) -> ::core::option::Option<&(dyn ::core::error::Error + 'static)> {
                <#source_ty as ::because::#private::Slot>::source(&self.#source)
            }
        }
    });

    let message_impl = quote_spanned! {super::located_at(message_ty)=>
        impl ::because::#private::Message for #message_ty {
            type Error = #ident;

            #[inline]
            fn into_error(self) -> #ident {
                <#ident as ::core::convert::From<#message_ty>>::from(self)
            }
        }
    };

    let name = ident.unraw().to_string();
    let f = Ident::new("f", Span::mixed_site());

    tokens.extend(quote! {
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
    });

    Ok(())
}

fn parse<'a>(cx: &Ctxt, input: &'a DeriveInput) -> Result<Model<'a>, ContextError> {
    let ident = &input.ident;

    let fields = match &input.data {
        Data::Struct(data) => data.fields.iter().collect(),
        _ => Vec::new(),
    };

    let message = find(cx, input, &fields, "message");
    let source = find(cx, input, &fields, "source");

    if let (Ok(Some(message)), Ok(Some(source))) = (&message, &source) {
        if ptr::eq(*message, *source) {
            let span = source.ident.as_ref().map_or(source.ty.span(), Ident::span);

            cx.report(Error::new(
                span,
                "the same field can't be both the message and the source",
            ));
        }
    }

    for field in &fields {
        if let Some((eq, value)) = &field.default {
            cx.error(
                quote!(#eq #value),
                "a field can't have a default value, it's filled in with `Default::default()`",
            );
        }
    }

    match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(..) => {}
            _ => return Err(cx.error(ident, "an error must have named fields")),
        },
        _ => return Err(cx.error(ident, "an error has to be a struct")),
    }

    let Some(message) = message? else {
        return Err(cx.error(
            ident,
            "missing a field named `message` or marked with #[message]",
        ));
    };

    let source = source?;

    let fields = fields.into_iter().filter_map(|field| {
        let role = if ptr::eq(field, message) {
            Role::Message
        } else if source.is_some_and(|source| ptr::eq(field, source)) {
            Role::Source
        } else {
            Role::Other
        };

        Some(Field {
            name: field.ident.as_ref()?,
            ty: &field.ty,
            role,
        })
    });

    Ok(Model {
        ident,
        fields: fields.collect(),
        message,
        source,
    })
}

/// Find the field marked with the attribute `#[name]`, or else the one that is
/// called `name`.
///
/// This fails if the attribute is there, but doesn't say which field it is.
fn find<'a>(
    cx: &Ctxt,
    input: &DeriveInput,
    fields: &[&'a syn::Field],
    name: &str,
) -> Result<Option<&'a syn::Field>, ContextError> {
    let mut misplaced = None;
    let mut ambiguous = None;
    let mut marked: Option<&syn::Field> = None;

    for attr in super::attributes(&input.attrs, name) {
        let kind = super::kind(&input.data);
        let message = format!("#[{name}] has to be on a field, not the {kind}");
        misplaced = Some(cx.error(attr, &message));
    }

    for &field in fields {
        for attr in super::attributes(&field.attrs, name) {
            if let Some(first) = marked {
                let message = format!("only one #[{name}] attribute can be used");
                let error = cx.error(attr, &message);

                if !ptr::eq(first, field) {
                    ambiguous = Some(error);
                }

                continue;
            }

            if !matches!(attr.meta, Meta::Path(..)) {
                let message = format!("#[{name}] doesn't take arguments on a field");
                cx.error(attr, &message);
            }

            marked = Some(field);
        }
    }

    if let Some(error) = ambiguous {
        return Err(error);
    }

    let field = marked.or_else(|| {
        let mut fields = fields.iter().copied();
        fields.find(|field| {
            field
                .ident
                .as_ref()
                .is_some_and(|ident| ident.unraw() == name)
        })
    });

    match (field, misplaced) {
        (None, Some(error)) => Err(error),
        (field, _) => Ok(field),
    }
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
