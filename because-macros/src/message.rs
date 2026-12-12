use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Data, DeriveInput, Field, Fields, LitStr, Token};

use super::{ContextError, Ctxt};

struct Model<'a> {
    ident: &'a Ident,
    arms: Vec<Arm<'a>>,
}

/// One of the variants, or all of a struct.
struct Arm<'a> {
    variant: Option<&'a Ident>,
    fields: &'a Fields,
    format: Format,
}

/// The contents of a `#[message("...", args...)]` attribute.
struct Format {
    string: LitStr,
    /// Passed on as they are, including the comma in front.
    args: TokenStream,
}

impl Parse for Format {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let string = input.parse()?;

        if !input.is_empty() && !input.peek(Token![,]) {
            return Err(input.error("expected `,` after the format string"));
        }

        Ok(Self {
            string,
            args: input.parse()?,
        })
    }
}

pub(super) fn expand(
    cx: &Ctxt,
    input: &DeriveInput,
    tokens: &mut TokenStream,
) -> Result<(), ContextError> {
    let model = parse(cx, input)?;
    cx.check()?;

    let Model { ident, arms } = model;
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

fn expand_arm(f: &Ident, arm: &Arm<'_>) -> TokenStream {
    let Format { string, args } = &arm.format;

    let path = match arm.variant {
        Some(name) => quote!(Self::#name),
        None => quote!(Self),
    };

    let pattern = match arm.fields {
        Fields::Named(fields) => {
            let names = fields.named.iter().map(|field| &field.ident);
            quote!({ #(#names),* })
        }
        Fields::Unnamed(fields) => {
            // Spanned like the string, so that it can capture them.
            let names =
                (0..fields.unnamed.len()).map(|n| Ident::new(&format!("_{n}"), string.span()));
            quote!((#(#names),*))
        }
        Fields::Unit => quote!(),
    };

    quote!(#path #pattern => ::core::write!(#f, #string #args),)
}

fn parse<'a>(cx: &Ctxt, input: &'a DeriveInput) -> Result<Model<'a>, ContextError> {
    let ident = &input.ident;
    let mut arms = Vec::new();

    match &input.data {
        Data::Struct(data) => arms.push(Arm {
            variant: None,
            fields: &data.fields,
            format: parse_format(cx, ident, &input.attrs, &data.fields)?,
        }),
        Data::Enum(data) => {
            for attr in super::attributes(&input.attrs, "message") {
                cx.error(attr, "#[message] has to be on the variants, not the enum");
            }

            for variant in &data.variants {
                let format = parse_format(cx, &variant.ident, &variant.attrs, &variant.fields);

                // Otherwise it has been reported, and there are more variants.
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
            return Err(cx.error(ident, "a message can't be a union"));
        }
    }

    Ok(Model { ident, arms })
}

/// The format of the variant or struct called `name`.
fn parse_format<'a>(
    cx: &Ctxt,
    name: &Ident,
    attrs: &[Attribute],
    fields: impl IntoIterator<Item = &'a Field>,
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
        (Some(format), _) => format,
        // It isn't missing, but in the wrong place.
        (None, Some(error)) => Err(error),
        (None, None) => Err(cx.error(name, "missing #[message(\"...\")] attribute")),
    }
}

/// Parse the `#[message("...")]` attribute, if there is one.
fn parse_attributes(cx: &Ctxt, attrs: &[Attribute]) -> Option<Result<Format, ContextError>> {
    let mut attrs = super::attributes(attrs, "message");
    let attr = attrs.next()?;

    let format = match super::arguments(attr) {
        Some(list) => list.parse_args().map_err(|error| cx.report(error)),
        None => Err(cx.error(attr, "expected a format string, as in #[message(\"...\")]")),
    };

    for attr in attrs {
        cx.error(attr, "duplicate #[message(\"...\")] attribute");
    }

    Some(format)
}
