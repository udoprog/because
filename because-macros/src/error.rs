use std::ptr;

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Error, Fields, GenericArgument, GenericParam, Generics, Ident,
    Meta, PathArguments, Type, TypeParam,
};

use super::{ContextError, Ctxt, dummy};

struct Model<'a> {
    ident: &'a Ident,
    generics: &'a Generics,
    fields: Vec<Field<'a>>,
    message: Result<Message<'a>, ContextError>,
    /// This fails if there is a source, but not which field it is.
    source: Result<Option<&'a syn::Field>, ContextError>,
}

struct Message<'a> {
    field: &'a syn::Field,
    /// The type of the message itself, which is the one in the box if the field
    /// is marked with `#[error(boxed)]`.
    ty: &'a Type,
    is_boxed: bool,
}

struct Field<'a> {
    name: &'a Ident,
    ty: &'a Type,
    role: Role,
}

/// The attribute with `#[error(boxed)]`, unless there is a mistake in it.
type Marker<'a> = Result<&'a Attribute, ContextError>;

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

    let Message {
        field,
        ty: message_ty,
        is_boxed,
    } = message?;
    let source = source?;

    let (message, field_ty) = (&field.ident, &field.ty);
    let message_span = super::located_at(field_ty);
    let source = source.map(|source| (&source.ident, &source.ty));

    let from = Ident::new("message", Span::mixed_site());

    let init = fields.iter().map(|field| {
        let Field { name, ty, role } = field;
        let span = super::located_at(ty);

        match role {
            Role::Message if is_boxed => quote_spanned! {span=>
                #name: <#ty as ::core::convert::From<#message_ty>>::from(#from)
            },
            Role::Message => quote!(#name: #from),
            Role::Source => {
                quote_spanned!(span=> #name: <#ty as ::because::__private::Slot>::empty())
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
            // This is what the error displays as too. Using that means that the
            // type is only reported once if it can't be displayed.
            Role::Message => quote!(.field(#string, &::because::__private::Quoted(self))),
            Role::Source | Role::Other => quote_spanned!(span=> .field(#string, &self.#name)),
        }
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

    let check = (!is_boxed).then(|| {
        quote_spanned! {message_span=>
            {
                use ::because::__private::Unboxed as _;
                ::because::__private::Check::<#field_ty>::new().__check();
            }
        }
    });

    let name = ident.unraw().to_string();
    let f = Ident::new("f", Span::mixed_site());

    let display = quote_spanned! {message_span=>
        <#message_ty as ::core::fmt::Display>::fmt(&self.#message, #f)
    };

    tokens.extend(quote! {
        #[automatically_derived]
        #message_impl

        #because

        #[automatically_derived]
        impl ::core::convert::From<#message_ty> for #ident {
            #[inline]
            #[allow(deprecated)]
            fn from(#from: #message_ty) -> Self {
                #check
                Self { #(#init,)* }
            }
        }

        #[automatically_derived]
        impl ::core::fmt::Display for #ident {
            #[inline]
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                if #f.alternate() {
                    return ::because::__private::chain(self, #f);
                }

                #display
            }
        }

        #[automatically_derived]
        impl ::core::fmt::Debug for #ident {
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                if !#f.alternate() {
                    return ::because::__private::report(self, #f);
                }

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

    let message_ty = message.ty;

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
        quote_spanned!(span=> ::because::__private::Message for #message_ty),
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
    let fill = source_ty.map(|ty| quote!(#ty: ::because::__private::Fill<#param>,));

    let mut generics = Generics::clone(generics);
    let type_param = TypeParam::from(param.clone());
    generics.params.push(GenericParam::Type(type_param));

    tokens.extend(dummy::implement(
        Span::call_site(),
        &generics,
        quote!(::because::__private::Because<#param, #ident #ty_generics> for #message_ty),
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

    let mut misplaced = None;

    for attr in super::attributes(&input.attrs, "error") {
        let kind = super::kind(&input.data);
        let message = format!("#[error] has to be on the message, not the {kind}");
        misplaced = Some(cx.error(attr, &message));
    }

    let markers = fields.iter().map(|field| parse_marker(cx, &field.attrs));
    let markers = markers.collect::<Vec<_>>();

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
        (Ok(Some(field)), _) => {
            let mut marker = misplaced.map(Err);

            for (&other, found) in fields.iter().zip(markers) {
                if ptr::eq(other, field) {
                    marker = found.or(marker);
                } else if let Some(Ok(attr)) = found {
                    cx.error(attr, "#[error(boxed)] has to be on the message");
                }
            }

            Ok(parse_message(cx, field, marker))
        }
        (Err(error), _) | (Ok(None), Some(error)) => Err(error),
        (Ok(None), None) => Err(cx.error(
            ident,
            "missing a field named `message` or marked with #[message]",
        )),
    };

    let is_message = |field| matches!(&message, Ok(message) if ptr::eq(field, message.field));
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

/// The message is in a box if its field has a `marker`. One with a mistake in it
/// still says so.
fn parse_message<'a>(cx: &Ctxt, field: &'a syn::Field, marker: Option<Marker<'_>>) -> Message<'a> {
    let boxed = marker.as_ref().and_then(|_| unboxed(&field.ty));

    if let (Some(Ok(_)), None) = (marker, boxed) {
        cx.error(
            &field.ty,
            "the type of a boxed message has to be written out as `Box<...>`",
        );
    }

    Message {
        field,
        ty: boxed.unwrap_or(&field.ty),
        is_boxed: boxed.is_some(),
    }
}

/// Parse all of the `#[error(..)]` attributes on a field, where the only option
/// is `boxed`. This is the attribute with it, if there are any.
fn parse_marker<'a>(cx: &Ctxt, attrs: &'a [Attribute]) -> Option<Marker<'a>> {
    const EXPECTED: &str = "expected `boxed`";

    let mut boxed = None;
    let mut wrong = None;

    for attr in super::attributes(attrs, "error") {
        let Some(list) = super::arguments(attr) else {
            let message = "expected an option in parentheses, as in #[error(boxed)]";
            wrong = Some(cx.error(attr, message));
            continue;
        };

        for (option, comma) in super::split(list.tokens.clone()) {
            let name = syn::parse2::<Ident>(option.clone());

            if option.is_empty() {
                wrong = Some(cx.error(comma, EXPECTED));
            } else if !name.is_ok_and(|name| name == "boxed") {
                wrong = Some(cx.error(option, EXPECTED));
            } else if boxed.is_some() {
                wrong = Some(cx.error(option, "this option has already been given"));
            } else {
                boxed = Some(attr);
            }
        }
    }

    wrong.map(Err).or(boxed.map(Ok))
}

/// The only type argument of `ty`, which is what's in it if it's a box. An alias
/// can have any name, so it isn't looked at. The compiler reports anything that
/// can't be made from the argument.
fn unboxed(ty: &Type) -> Option<&Type> {
    let path = match ty {
        Type::Group(ty) => return unboxed(&ty.elem),
        Type::Paren(ty) => return unboxed(&ty.elem),
        Type::Path(ty) => &ty.path,
        _ => return None,
    };

    let PathArguments::AngleBracketed(arguments) = &path.segments.last()?.arguments else {
        return None;
    };

    let mut types = arguments.args.iter().filter_map(|argument| match argument {
        GenericArgument::Type(ty) => Some(ty),
        _ => None,
    });

    match (types.next(), types.next()) {
        (Some(ty), None) => Some(ty),
        _ => None,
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
