//! What the derives generate for input with mistakes, so that using the type
//! isn't reported as well.
//!
//! The code never compiles, so none of it runs. All that matters is that it
//! doesn't add errors, so an implementation is left out if it could. The
//! exception is one that has the same errors once the mistakes are fixed, like
//! a message which belongs to two errors. That is a mistake of its own.

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{GenericArgument, GenericParam, Generics, PathArguments, PathSegment, Type};

/// An implementation with the generic parameters and `where` clause in
/// `generics`, where `header` is what comes after `impl<..>`.
pub(super) fn implement(
    span: Span,
    generics: &Generics,
    header: TokenStream,
    bounds: TokenStream,
    body: TokenStream,
) -> TokenStream {
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let predicates = where_clause
        .into_iter()
        .flat_map(|clause| &clause.predicates);

    quote_spanned! {span=>
        #[automatically_derived]
        impl #impl_generics #header
        where
            #(#predicates,)*
            #bounds
        {
            #body
        }
    }
}

/// An implementation of the formatting trait called `name`.
pub(super) fn format(ident: &Ident, generics: &Generics, name: &str) -> TokenStream {
    let (_, ty_generics, _) = generics.split_for_impl();
    let span = Span::call_site();
    let name = Ident::new(name, span);

    implement(
        span,
        generics,
        quote_spanned!(span=> ::core::fmt::#name for #ident #ty_generics),
        TokenStream::new(),
        quote_spanned! {span=>
            fn fmt(&self, _: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                loop {}
            }
        },
    )
}

/// Implementations of `Display`, `Debug` and `Error`.
pub(super) fn error(ident: &Ident, generics: &Generics) -> TokenStream {
    let (_, ty_generics, _) = generics.split_for_impl();
    let mut tokens = format(ident, generics, "Display");
    tokens.extend(format(ident, generics, "Debug"));

    tokens.extend(implement(
        Span::call_site(),
        generics,
        quote!(::core::error::Error for #ident #ty_generics),
        TokenStream::new(),
        TokenStream::new(),
    ));

    tokens
}

/// An implementation of `From<#ty>`.
pub(super) fn from(ident: &Ident, generics: &Generics, ty: &Type) -> TokenStream {
    let (_, ty_generics, _) = generics.split_for_impl();
    let span = super::located_at(ty);

    implement(
        span,
        generics,
        quote_spanned!(span=> ::core::convert::From<#ty> for #ident #ty_generics),
        // Type parameters can be `?Sized`.
        quote_spanned!(span=> Self: ::core::marker::Sized, #ty: ::core::marker::Sized),
        quote_spanned! {span=>
            fn from(_: #ty) -> Self {
                loop {}
            }
        },
    )
}

/// What can be told about a type from how it's written.
#[derive(Clone, Copy)]
pub(super) enum Shape<'a> {
    /// One of the type parameters.
    Param,
    /// A path, with the segment it ends in.
    Named(&'a PathSegment),
    /// Something with a syntax of its own, such as a reference or a tuple.
    Other,
    /// It could be any type, since it's a macro or an associated type.
    Unknown,
}

impl<'a> Shape<'a> {
    pub(super) fn new(generics: &Generics, ty: &'a Type) -> Self {
        let is_param = |ident: &Ident| {
            let mut params = generics.type_params();
            params.any(|param| param.ident.unraw() == ident.unraw())
        };

        match ty {
            Type::Group(ty) => Self::new(generics, &ty.elem),
            Type::Paren(ty) => Self::new(generics, &ty.elem),
            Type::Path(ty) if ty.qself.is_none() => {
                let path = &ty.path;

                if path.get_ident().is_some_and(is_param) {
                    return Self::Param;
                }

                match (path.segments.first(), path.segments.last()) {
                    (Some(first), Some(last))
                        if first.ident != "Self" && !is_param(&first.ident) =>
                    {
                        Self::Named(last)
                    }
                    _ => Self::Unknown,
                }
            }
            Type::Array(..)
            | Type::FnPtr(..)
            | Type::Never(..)
            | Type::Ptr(..)
            | Type::Reference(..)
            | Type::Slice(..)
            | Type::TraitObject(..)
            | Type::Tuple(..) => Self::Other,
            _ => Self::Unknown,
        }
    }

    /// Whether two types written differently could be the same one, such as
    /// `io::Error` and `std::io::Error`.
    pub(super) fn overlaps(self, other: Self) -> bool {
        match (self, other) {
            (Self::Named(a), Self::Named(b)) => a.ident.unraw() == b.ident.unraw(),
            (Self::Named(..), Self::Other) | (Self::Other, Self::Named(..)) => false,
            _ => true,
        }
    }
}

/// Whether `ty` depends on the generic parameters, if there are any. `Self`
/// does too, since it stands for a type that has them.
pub(super) fn is_generic(generics: &Generics, ty: &Type) -> bool {
    let is_used = |name: &str| mentions(ty.to_token_stream(), name);

    let mut params = generics.params.iter().map(|param| match param {
        GenericParam::Lifetime(param) => &param.lifetime.ident,
        GenericParam::Type(param) => &param.ident,
        GenericParam::Const(param) => &param.ident,
    });

    params.any(|name| is_used("Self") || is_used(&name.unraw().to_string()))
}

/// Whether `ty` can be converted into the type called `ident`, without
/// conflicting with the conversion of every type into itself.
pub(super) fn can_convert(ident: &Ident, generics: &Generics, ty: &Type) -> bool {
    if !is_generic(generics, ty) {
        return true;
    }

    match Shape::new(generics, ty) {
        Shape::Named(name) => name.ident.unraw() != ident.unraw(),
        Shape::Param | Shape::Other => true,
        Shape::Unknown => false,
    }
}

/// Whether `ty` can be made the message of an error with these parameters.
pub(super) fn can_be_message(generics: &Generics, ty: &Type) -> bool {
    let Generics {
        params,
        where_clause,
        ..
    } = generics;

    // Only a path can be the name of a type in the same crate as the error.
    let Shape::Named(message) = Shape::new(generics, ty) else {
        return false;
    };

    // `Self` would be the message instead of the error.
    if mentions(quote!(#params #where_clause), "Self") {
        return false;
    }

    if params.is_empty() {
        return true;
    }

    // These only belong to the crate if their argument does, which a parameter
    // doesn't.
    if message.ident == "Box" || message.ident == "Pin" {
        return false;
    }

    // Bounds which follow from the fields of the error, such as `T: 'a`, might
    // not follow from the message.
    if generics.lifetimes().next().is_some() && params.len() > 1 {
        return false;
    }

    // Every parameter has to be determined by the message.
    let PathArguments::AngleBracketed(arguments) = &message.arguments else {
        return false;
    };

    params.iter().all(|param| {
        arguments
            .args
            .iter()
            .any(|argument| match (param, argument) {
                (GenericParam::Lifetime(param), GenericArgument::Lifetime(lifetime)) => {
                    param.lifetime == *lifetime
                }
                (GenericParam::Type(param), GenericArgument::Type(Type::Path(ty))) => {
                    ty.path.is_ident(&param.ident)
                }
                (GenericParam::Const(param), GenericArgument::Type(Type::Path(ty))) => {
                    ty.path.is_ident(&param.ident)
                }
                _ => false,
            })
    })
}

/// Whether `name` is used anywhere in `tokens`.
fn mentions(tokens: TokenStream, name: &str) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => ident.unraw() == name,
        TokenTree::Group(group) => mentions(group.stream(), name),
        _ => false,
    })
}
