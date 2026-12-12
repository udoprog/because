use std::collections::HashMap;

use proc_macro2::{Ident, Punct, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::{Attribute, Data, DeriveInput, Fields, Type};

use super::{ContextError, Ctxt, private};

struct Model<'a> {
    ident: &'a Ident,
    variants: Vec<Variant<'a>>,
}

struct Variant<'a> {
    name: &'a Ident,
    ty: &'a Type,
    options: Options,
}

struct Options {
    kind: Kind,
    from: bool,
}

/// How a source is turned into something which implements `Error`.
#[derive(Clone, Copy)]
enum Kind {
    Error,
    Debug,
    Display,
}

pub(super) fn expand(
    cx: &Ctxt,
    input: &DeriveInput,
    tokens: &mut TokenStream,
) -> Result<(), ContextError> {
    let model = parse(cx, input)?;
    cx.check()?;

    let Model { ident, variants } = model;
    let error = Ident::new("error", Span::mixed_site());
    let source = Ident::new("source", Span::mixed_site());

    let froms = variants.iter().filter(|variant| variant.options.from);

    let froms = froms.map(|Variant { name, ty, .. }| {
        quote_spanned! {super::located_at(ty)=>
            #[automatically_derived]
            impl ::core::convert::From<#ty> for #ident {
                #[inline]
                fn from(#error: #ty) -> Self {
                    Self::#name(#error)
                }
            }
        }
    });

    let body = if variants.is_empty() {
        quote!(match *self {})
    } else {
        let arms = variants.iter().map(|Variant { name, ty, options }| {
            let as_error = match options.kind {
                Kind::Error => quote!(<#ty as ::because::#private::AsError>::as_error),
                Kind::Debug => quote!(::because::#private::debug::<#ty>),
                Kind::Display => quote!(::because::#private::display::<#ty>),
            };

            quote!(Self::#name(#error) => #as_error(#error),)
        });

        quote!(match self { #(#arms)* })
    };

    tokens.extend(quote! {
        #(#froms)*

        #[automatically_derived]
        impl ::because::#private::Source for #ident {
            #[inline]
            #[allow(deprecated)]
            fn as_error(&self) -> &(dyn ::core::error::Error + 'static) {
                #body
            }
        }

        #[automatically_derived]
        impl ::because::#private::Store for #ident {
            type Source = Self;

            #[inline]
            fn store(#source: Self) -> Self {
                #source
            }

            #[inline]
            fn load(&self) -> &Self {
                self
            }
        }
    });

    Ok(())
}

fn parse<'a>(cx: &Ctxt, input: &'a DeriveInput) -> Result<Model<'a>, ContextError> {
    let ident = &input.ident;

    for attr in super::attributes(&input.attrs, "source") {
        let kind = super::kind(&input.data);
        let message = format!("#[source] has to be on the variants, not the {kind}");
        cx.error(attr, &message);
    }

    let Data::Enum(data) = &input.data else {
        return Err(cx.error(ident, "a source has to be an enum"));
    };

    let mut variants = Vec::new();
    let mut types = HashMap::new();

    for variant in &data.variants {
        // Otherwise it has been reported, and there are more variants.
        let Ok(parsed) = parse_variant(cx, variant) else {
            continue;
        };

        let Variant { name, ty, options } = &parsed;

        if options.from {
            // Types can only be compared as they are written. For those which
            // turn out to be the same anyway, the compiler reports conflicting
            // implementations.
            let written = ty.to_token_stream().to_string();

            if let Some(first) = types.get(&written) {
                let fields = &variant.fields;
                let message = format!(
                    "`{first}` has the same type, \
                    so one of them has to be marked with #[source(no_from)]"
                );
                cx.error(quote!(#name #fields), &message);
            } else {
                types.insert(written, *name);
            }
        }

        variants.push(parsed);
    }

    Ok(Model { ident, variants })
}

fn parse_variant<'a>(cx: &Ctxt, variant: &'a syn::Variant) -> Result<Variant<'a>, ContextError> {
    let name = &variant.ident;
    let options = parse_options(cx, &variant.attrs);
    let mut misplaced = None;

    for field in &variant.fields {
        for attr in super::attributes(&field.attrs, "source") {
            misplaced = Some(cx.error(attr, "#[source] has to be on the variant, not its field"));
        }
    }

    let field = match &variant.fields {
        Fields::Unnamed(fields) if fields.unnamed.len() == 1 => fields.unnamed.first(),
        _ => None,
    };

    let Some(field) = field else {
        return Err(cx.error(name, "a source variant must have exactly one unnamed field"));
    };

    match misplaced {
        Some(error) => Err(error),
        None => Ok(Variant {
            name,
            ty: &field.ty,
            options: options?,
        }),
    }
}

/// Parse the options in all of the `#[source(..)]` attributes on a variant.
///
/// This fails if something in them can't be understood. It could have been
/// meant as any of the options.
fn parse_options(cx: &Ctxt, attrs: &[Attribute]) -> Result<Options, ContextError> {
    const EXPECTED: &str = "expected one of `debug`, `display`, or `no_from`";

    let mut debug = false;
    let mut display = false;
    let mut no_from = false;
    let mut unclear = None;

    for attr in super::attributes(attrs, "source") {
        let Some(list) = super::arguments(attr) else {
            let message = "expected options in parentheses, as in #[source(debug)]";
            unclear = Some(cx.error(attr, message));
            continue;
        };

        for (option, comma) in split(list.tokens.clone()) {
            if option.is_empty() {
                unclear = Some(cx.error(comma, EXPECTED));
                continue;
            }

            let name = syn::parse2::<Ident>(option.clone()).map(|ident| ident.to_string());

            let (seen, other) = match name.as_deref() {
                Ok("debug") => (&mut debug, display),
                Ok("display") => (&mut display, debug),
                Ok("no_from") => (&mut no_from, false),
                _ => {
                    unclear = Some(cx.error(option, EXPECTED));
                    continue;
                }
            };

            if *seen {
                cx.error(option, "this option has already been given");
            } else if other {
                cx.error(option, "only one of `debug` and `display` can be used");
            }

            *seen = true;
        }
    }

    if let Some(error) = unclear {
        return Err(error);
    }

    Ok(Options {
        kind: match (debug, display) {
            (true, _) => Kind::Debug,
            (_, true) => Kind::Display,
            _ => Kind::Error,
        },
        from: !no_from,
    })
}

/// Split at the commas. The parsers in syn stop at the first error, but this
/// makes it possible to go on with the next option.
fn split(tokens: TokenStream) -> Vec<(TokenStream, Option<Punct>)> {
    let mut items = Vec::new();
    let mut item = TokenStream::new();

    for token in tokens {
        match token {
            TokenTree::Punct(punct) if punct.as_char() == ',' => {
                items.push((std::mem::take(&mut item), Some(punct)));
            }
            token => item.extend([token]),
        }
    }

    if !item.is_empty() {
        items.push((item, None));
    }

    items
}
