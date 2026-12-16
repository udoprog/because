use proc_macro2::{Ident, Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::{Attribute, Data, DeriveInput, Fields, Generics};

use super::format::{Arg, Format, Unresolved, Value};
use super::{ContextError, Ctxt, dummy, field};

pub(super) struct Model<'a> {
    pub(super) ident: &'a Ident,
    pub(super) generics: &'a Generics,
    pub(super) arms: Vec<Arm<'a>>,
}

/// One of the variants, or all of a struct.
pub(super) struct Arm<'a> {
    pub(super) variant: Option<&'a Ident>,
    pub(super) fields: &'a Fields,
    format: Format,
}

/// Which derive the message is parsed for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Owner {
    Message,
    /// An error with a message of its own, where `#[error]` is the derive's
    /// attribute.
    Error,
}

pub(super) fn expand(
    cx: &Ctxt,
    input: &DeriveInput,
    tokens: &mut TokenStream,
) -> Result<(), ContextError> {
    let model = parse(cx, input, Owner::Message);

    if let Err(error) = cx.check() {
        expand_dummy(&model, tokens);
        return Err(error);
    }

    let f = Ident::new("f", Span::mixed_site());
    let ident = model.ident;
    let body = display(&f, &model.arms);

    tokens.extend(quote! {
        #[automatically_derived]
        impl ::core::fmt::Display for #ident {
            #[inline]
            #[allow(unused_variables)]
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #body
            }
        }
    });

    Ok(())
}

fn expand_dummy(model: &Model<'_>, tokens: &mut TokenStream) {
    let Model {
        ident, generics, ..
    } = model;

    tokens.extend(dummy::format(ident, generics, "Display"));
}

/// The body of `Display::fmt`, which writes to `f`.
pub(super) fn display(f: &Ident, arms: &[Arm<'_>]) -> TokenStream {
    if arms.is_empty() {
        return quote!(match *self {});
    }

    let arms = arms.iter().map(|arm| expand_arm(f, arm));
    quote!(match self { #(#arms)* })
}

fn expand_arm(f: &Ident, arm: &Arm<'_>) -> TokenStream {
    let Format { string, args } = &arm.format;

    let pattern = arm.pattern();

    let args = args.iter().map(|Arg { name, value }| {
        let name = name.iter();

        let value = match value {
            Value::Field {
                index,
                is_displayed,
            } => {
                let binding = field::binding(*index, string.span());

                if *is_displayed {
                    quote_spanned!(string.span()=> *::because::__private::Field::new(#binding).__as_display())
                } else {
                    quote_spanned!(string.span()=> *#binding)
                }
            }
            Value::Expr(expr) => quote!(#expr),
        };

        quote!(#(#name =)* #value)
    });

    quote!(#pattern => ::core::write!(#f, #string #(, #args)*),)
}

impl Arm<'_> {
    /// A pattern which binds every field to its [`field::binding`].
    pub(super) fn pattern(&self) -> TokenStream {
        let path = match self.variant {
            Some(name) => quote!(Self::#name),
            None => quote!(Self),
        };

        let members = self.fields.members();
        let bindings =
            (0..self.fields.len()).map(|index| field::binding(index, Span::mixed_site()));
        quote!(#path { #(#members: #bindings),* })
    }
}

pub(super) fn parse<'a>(cx: &Ctxt, input: &'a DeriveInput, owner: Owner) -> Model<'a> {
    let ident = &input.ident;
    let mut arms = Vec::new();

    // Arms with a mistake are left out. It has been reported, and there can be
    // more variants.
    match &input.data {
        Data::Struct(data) => {
            if let Ok(format) = parse_format(cx, owner, ident, &input.attrs, &data.fields) {
                arms.push(Arm {
                    variant: None,
                    fields: &data.fields,
                    format,
                });
            }
        }
        Data::Enum(data) => {
            for attr in super::attributes(&input.attrs, "message") {
                cx.error(attr, "#[message] has to be on the variants, not the enum");
            }

            for variant in &data.variants {
                let format =
                    parse_format(cx, owner, &variant.ident, &variant.attrs, &variant.fields);

                if let Ok(format) = format {
                    arms.push(Arm {
                        variant: Some(&variant.ident),
                        fields: &variant.fields,
                        format,
                    });
                }
            }
        }
        Data::Union(..) => {
            parse_attributes(cx, &input.attrs);
            cx.error(ident, "a message can't be a union");
        }
    }

    Model {
        ident,
        generics: &input.generics,
        arms,
    }
}

/// The format of the variant or struct called `name`.
fn parse_format(
    cx: &Ctxt,
    owner: Owner,
    name: &Ident,
    attrs: &[Attribute],
    fields: &Fields,
) -> Result<Format, ContextError> {
    let format = parse_attributes(cx, attrs);
    let mut misplaced = None;

    for field in fields {
        for attr in super::attributes(&field.attrs, "message") {
            misplaced = Some(cx.error(
                attr,
                "#[message] has to be on the variant or struct, not a field",
            ));
        }
    }

    // As in thiserror, which isn't how it's written here.
    let error = super::attributes(attrs, "error").next();
    let error = error.filter(|_| owner == Owner::Error);

    match (format, misplaced, error) {
        (Some(format), _, _) => format?.resolve(cx, fields),
        // It isn't missing, but in the wrong place.
        (None, Some(error), _) => Err(error),
        (None, None, Some(attr)) => Err(cx.error(
            attr,
            "the message is written as #[message(\"...\")], not with #[error]",
        )),
        (None, None, None) => Err(cx.error(name, "missing #[message(\"...\")] attribute")),
    }
}

/// Parse the `#[message("...")]` attribute, if there is one.
fn parse_attributes(cx: &Ctxt, attrs: &[Attribute]) -> Option<Result<Unresolved, ContextError>> {
    let mut attrs = super::attributes(attrs, "message");
    let attr = attrs.next()?;

    let format = match super::arguments(attr) {
        Some(list) => Unresolved::parse(list).map_err(|error| cx.report(error)),
        None => Err(cx.error(attr, "expected a format string, as in #[message(\"...\")]")),
    };

    for attr in attrs {
        cx.error(attr, "duplicate #[message(\"...\")] attribute");
    }

    Some(format)
}
