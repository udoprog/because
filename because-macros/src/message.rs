use proc_macro2::{Ident, Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::{Attribute, Data, DeriveInput, Fields, Generics};

use super::format::{Arg, Format, Unresolved, Value};
use super::{ContextError, Ctxt, dummy, field, private};

struct Model<'a> {
    ident: &'a Ident,
    generics: &'a Generics,
    arms: Vec<Arm<'a>>,
}

/// One of the variants, or all of a struct.
struct Arm<'a> {
    variant: Option<&'a Ident>,
    fields: &'a Fields,
    format: Format,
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

    let Model { ident, arms, .. } = model;
    let f = Ident::new("f", Span::mixed_site());

    let body = if arms.is_empty() {
        quote!(match *self {})
    } else {
        let arms = arms.iter().map(|arm| expand_arm(&f, arm));
        quote!(match self { #(#arms)* })
    };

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

fn expand_arm(f: &Ident, arm: &Arm<'_>) -> TokenStream {
    let Format { string, args } = &arm.format;

    let path = match arm.variant {
        Some(name) => quote!(Self::#name),
        None => quote!(Self),
    };

    let members = arm.fields.members();
    let bindings = (0..arm.fields.len()).map(|index| field::binding(index, Span::mixed_site()));

    let args = args.iter().map(|Arg { name, value }| {
        let name = name.iter();

        let value = match value {
            Value::Field {
                index,
                is_displayed,
            } => {
                let binding = field::binding(*index, string.span());

                if *is_displayed {
                    quote_spanned!(string.span()=> *::because::#private::Field::new(#binding).__as_display())
                } else {
                    quote_spanned!(string.span()=> *#binding)
                }
            }
            Value::Expr(expr) => quote!(#expr),
        };

        quote!(#(#name =)* #value)
    });

    quote!(#path { #(#members: #bindings),* } => ::core::write!(#f, #string #(, #args)*),)
}

fn parse<'a>(cx: &Ctxt, input: &'a DeriveInput) -> Model<'a> {
    let ident = &input.ident;
    let mut arms = Vec::new();

    // Arms with a mistake are left out. It has been reported, and there can be
    // more variants.
    match &input.data {
        Data::Struct(data) => {
            if let Ok(format) = parse_format(cx, ident, &input.attrs, &data.fields) {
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
                let format = parse_format(cx, &variant.ident, &variant.attrs, &variant.fields);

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

    match (format, misplaced) {
        (Some(format), _) => format?.resolve(cx, fields),
        // It isn't missing, but in the wrong place.
        (None, Some(error)) => Err(error),
        (None, None) => Err(cx.error(name, "missing #[message(\"...\")] attribute")),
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
