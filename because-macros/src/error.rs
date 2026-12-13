use std::ptr;

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Fields, GenericParam, Generics, Ident, Meta, Type, TypeParam};

use super::{ContextError, Ctxt, dummy, private};

struct Model<'a> {
    ident: &'a Ident,
    generics: &'a Generics,
    fields: Vec<Field<'a>>,
    message: Result<&'a syn::Field, ContextError>,
    /// This fails if there is a source, but not which field it is.
    source: Result<Option<&'a syn::Field>, ContextError>,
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
    let model = parse(cx, input);

    if let Err(error) = cx.check() {
        expand_dummy(&model, tokens);
        return Err(error);
    }

    let Model {
        ident,
        fields,
        message,
        source,
        ..
    } = model;

    let message = message?;
    let source = source?;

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
                if #f.alternate() {
                    return ::because::#private::chain(self, #f);
                }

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

fn expand_dummy(model: &Model<'_>, tokens: &mut TokenStream) {
    let Model {
        ident,
        generics,
        message,
        source,
        ..
    } = model;

    let (_, ty_generics, _) = generics.split_for_impl();

    tokens.extend(dummy::format(ident, generics, "Display"));
    tokens.extend(dummy::format(ident, generics, "Debug"));
    tokens.extend(dummy::implement(
        Span::call_site(),
        generics,
        quote!(::core::error::Error for #ident #ty_generics),
        TokenStream::new(),
        TokenStream::new(),
    ));

    let Ok(message) = message else {
        return;
    };

    let message_ty = &message.ty;

    if dummy::can_convert(ident, generics, message_ty) {
        tokens.extend(dummy::from(ident, generics, message_ty));
    }

    // `Because` requires `Message`.
    if !dummy::can_be_message(generics, message_ty) {
        return;
    }

    let span = super::located_at(message_ty);

    tokens.extend(dummy::implement(
        span,
        generics,
        quote_spanned!(span=> ::because::#private::Message for #message_ty),
        // Type parameters can be `?Sized`.
        quote_spanned! {span=>
            Self: ::core::marker::Sized,
            #ident #ty_generics: ::core::marker::Sized
        },
        quote_spanned! {span=>
            type Error = #ident #ty_generics;

            fn into_error(self) -> #ident #ty_generics {
                loop {}
            }
        },
    ));

    let source_ty = match source {
        Ok(Some(source)) => Some(&source.ty),
        Ok(None) => return,
        // It's unclear what it can be filled with, so any cause will do.
        Err(_) => None,
    };

    let Generics {
        params,
        where_clause,
        ..
    } = generics;

    let param = type_param(quote!(#ident #message_ty #source_ty #params #where_clause));
    let fill = source_ty.map(|ty| quote!(#ty: ::because::#private::Fill<#param>,));

    let mut generics = Generics::clone(generics);
    let type_param = TypeParam::from(param.clone());
    generics.params.push(GenericParam::Type(type_param));

    tokens.extend(dummy::implement(
        Span::call_site(),
        &generics,
        quote!(::because::#private::Because<#param, #ident #ty_generics> for #message_ty),
        quote! {
            Self: ::core::marker::Sized,
            #ident #ty_generics: ::core::marker::Sized,
            #fill
        },
        quote! {
            fn because(self, _: #param) -> #ident #ty_generics {
                loop {}
            }
        },
    ));
}

fn parse<'a>(cx: &Ctxt, input: &'a DeriveInput) -> Model<'a> {
    let ident = &input.ident;

    let fields = match &input.data {
        Data::Struct(data) => data.fields.iter().collect(),
        _ => Vec::new(),
    };

    let mut message = find(cx, input, &fields, "message");
    let source = find(cx, input, &fields, "source");

    if let (Ok(Some(first)), Ok(Some(second))) = (&message, &source) {
        if ptr::eq(*first, *second) {
            let span = second.ident.as_ref().map_or(second.ty.span(), Ident::span);

            message = Err(cx.report(Error::new(
                span,
                "the same field can't be both the message and the source",
            )));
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

    let wrong_item = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(..) => None,
            _ => Some(cx.error(ident, "an error must have named fields")),
        },
        _ => Some(cx.error(ident, "an error has to be a struct")),
    };

    let message = match (message, wrong_item) {
        (Ok(Some(message)), _) => Ok(message),
        (Err(error), _) | (Ok(None), Some(error)) => Err(error),
        (Ok(None), None) => Err(cx.error(
            ident,
            "missing a field named `message` or marked with #[message]",
        )),
    };

    let is_message = |field| matches!(message, Ok(message) if ptr::eq(field, message));
    let is_source = |field| matches!(source, Ok(Some(source)) if ptr::eq(field, source));

    let fields = fields.into_iter().filter_map(|field| {
        let role = if is_message(field) {
            Role::Message
        } else if is_source(field) {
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

    let fields = fields.collect();

    Model {
        ident,
        generics: &input.generics,
        fields,
        message,
        source,
    }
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
