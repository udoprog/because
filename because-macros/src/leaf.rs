//! The `Error` derive on a type with a message of its own, which is formatted
//! like the `Message` derive does. Such an error has no source.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Attribute, Data, DeriveInput, Fields, Ident};

use super::message::{self, Arm, Owner};
use super::{ContextError, Ctxt, dummy, field};

const NO_SOURCE: &str = "an error with a #[message(\"...\")] of its own can't have a source";

const NO_MESSAGE_FIELD: &str =
    "an error with a #[message(\"...\")] of its own can't have a message field";

const NO_OPTIONS: &str = "#[error] can't be used on an error with a #[message(\"...\")] of its own";

/// Whether the error has a message of its own, rather than a field with one.
pub(super) fn is_leaf(input: &DeriveInput) -> bool {
    match &input.data {
        Data::Enum(..) => true,
        Data::Struct(..) => super::attributes(&input.attrs, "message").next().is_some(),
        Data::Union(..) => false,
    }
}

pub(super) fn expand(
    cx: &Ctxt,
    input: &DeriveInput,
    tokens: &mut TokenStream,
) -> Result<(), ContextError> {
    let model = message::parse(cx, input, Owner::Error);
    check(cx, input);

    if let Err(error) = cx.check() {
        tokens.extend(dummy::error(model.ident, model.generics));
        return Err(error);
    }

    let ident = model.ident;
    let f = Ident::new("f", Span::mixed_site());
    let display = message::display(&f, &model.arms);
    let debug = debug(ident, &f, &model.arms);

    tokens.extend(quote! {
        #[automatically_derived]
        impl ::core::fmt::Display for #ident {
            #[inline]
            #[allow(unused_variables)]
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #display
            }
        }

        #[automatically_derived]
        impl ::core::fmt::Debug for #ident {
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                if !#f.alternate() {
                    return ::because::__private::report(self, #f);
                }

                #debug
            }
        }

        #[automatically_derived]
        impl ::core::error::Error for #ident {}
    });

    Ok(())
}

/// The body of `Debug::fmt` for `{:#?}`, which is laid out like the derived one.
fn debug(ident: &Ident, f: &Ident, arms: &[Arm<'_>]) -> TokenStream {
    if arms.is_empty() {
        return quote!(match *self {});
    }

    let arms = arms.iter().map(|arm| {
        let pattern = arm.pattern();
        let name = arm.variant.unwrap_or(ident).unraw().to_string();

        let fields = arm.fields.iter().enumerate().map(|(index, field)| {
            let binding = field::binding(index, Span::mixed_site());
            let span = super::located_at(&field.ty);

            match &field.ident {
                Some(name) => {
                    let name = name.unraw().to_string();
                    quote_spanned!(span=> .field(#name, &#binding))
                }
                None => quote_spanned!(span=> .field(&#binding)),
            }
        });

        let body = match arm.fields {
            Fields::Named(..) => quote!(#f.debug_struct(#name) #(#fields)* .finish()),
            Fields::Unnamed(..) => quote!(#f.debug_tuple(#name) #(#fields)* .finish()),
            Fields::Unit => quote!(#f.write_str(#name)),
        };

        quote!(#pattern => #body,)
    });

    quote!(match self { #(#arms)* })
}

/// Report what belongs to an error with a message field or a source. The
/// message itself has been parsed already.
fn check(cx: &Ctxt, input: &DeriveInput) {
    check_attributes(cx, &input.attrs);

    match &input.data {
        Data::Struct(data) => check_fields(cx, &data.fields, true),
        Data::Enum(data) => {
            for variant in &data.variants {
                for attr in super::attributes(&variant.attrs, "source") {
                    cx.error(attr, NO_SOURCE);
                }

                // Without a message, it's reported as the message in the wrong
                // form.
                if super::attributes(&variant.attrs, "message")
                    .next()
                    .is_some()
                {
                    for attr in super::attributes(&variant.attrs, "error") {
                        cx.error(attr, NO_OPTIONS);
                    }
                }

                check_fields(cx, &variant.fields, false);
            }
        }
        Data::Union(..) => {}
    }
}

fn check_attributes(cx: &Ctxt, attrs: &[Attribute]) {
    for attr in super::attributes(attrs, "source") {
        cx.error(attr, NO_SOURCE);
    }

    for attr in super::attributes(attrs, "error") {
        cx.error(attr, NO_OPTIONS);
    }
}

/// The fields of a struct can't look like those of an error with a message
/// field, and those of a variant can't look like a source.
fn check_fields(cx: &Ctxt, fields: &Fields, is_struct: bool) {
    for field in fields {
        let source = super::attributes(&field.attrs, "source").next();

        if let Some(attr) = source {
            cx.error(attr, NO_SOURCE);
        }

        for attr in super::attributes(&field.attrs, "error") {
            cx.error(attr, NO_OPTIONS);
        }

        let Some(ident) = &field.ident else {
            continue;
        };

        // A misplaced `#[message]` is reported where the message is parsed.
        let is_marked = super::attributes(&field.attrs, "message").next().is_some();

        if source.is_none() && ident.unraw() == "source" {
            cx.error(ident, NO_SOURCE);
        } else if is_struct && !is_marked && ident.unraw() == "message" {
            cx.error(ident, NO_MESSAGE_FIELD);
        }
    }
}
