use std::collections::HashMap;

use proc_macro2::{Ident, Punct, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::{Attribute, Data, DeriveInput, Fields, Generics, Type};

use super::dummy::{self, Shape};
use super::{ContextError, Ctxt, private};

struct Model<'a> {
    ident: &'a Ident,
    generics: &'a Generics,
    variants: Vec<Variant<'a>>,
}

struct Variant<'a> {
    name: &'a Ident,
    ty: &'a Type,
    options: Options,
}

struct Options {
    kind: Kind,
    from: Convert,
}

/// Whether the type of a variant is converted into it.
enum Convert {
    Yes,
    No,
    /// There's a mistake in the variant, which could have been meant as
    /// `no_from`.
    Unclear,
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
    let model = parse(cx, input);

    if let Err(error) = cx.check() {
        expand_dummy(&model, tokens);
        return Err(error);
    }

    let Model {
        ident, variants, ..
    } = model;

    let error = Ident::new("error", Span::mixed_site());
    let source = Ident::new("source", Span::mixed_site());

    let froms = variants
        .iter()
        .filter(|variant| matches!(variant.options.from, Convert::Yes));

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

fn expand_dummy(model: &Model<'_>, tokens: &mut TokenStream) {
    let Model {
        ident,
        generics,
        variants,
    } = model;

    let (_, ty_generics, _) = generics.split_for_impl();

    tokens.extend(dummy::implement(
        Span::call_site(),
        generics,
        quote!(::because::#private::Source for #ident #ty_generics),
        quote!(Self: ::core::marker::Sized + 'static),
        quote! {
            fn as_error(&self) -> &(dyn ::core::error::Error + 'static) {
                loop {}
            }
        },
    ));

    tokens.extend(dummy::implement(
        Span::call_site(),
        generics,
        quote!(::because::#private::Store for #ident #ty_generics),
        quote!(Self: ::core::marker::Sized + 'static),
        quote! {
            type Source = Self;

            fn store(_: Self) -> Self {
                loop {}
            }

            fn load(&self) -> &Self {
                loop {}
            }
        },
    ));

    for ty in conversions(ident, generics, variants) {
        tokens.extend(dummy::from(ident, generics, ty));
    }
}

/// The types which can be converted without the implementations conflicting.
fn conversions<'a>(ident: &Ident, generics: &Generics, variants: &[Variant<'a>]) -> Vec<&'a Type> {
    let mut types = Vec::new();
    let mut uncertain = Vec::new();

    for Variant { ty, options, .. } in variants {
        match options.from {
            // If these conflict, then it's for the same reason as without the
            // other mistakes.
            Convert::Yes if !dummy::is_generic(generics, ty) => types.push(*ty),
            Convert::Yes | Convert::Unclear => uncertain.push(*ty),
            Convert::No => {}
        }
    }

    for ty in uncertain {
        let shape = Shape::new(generics, ty);
        let mut others = types.iter().map(|other| Shape::new(generics, other));

        if dummy::can_convert(ident, generics, ty) && !others.any(|other| shape.overlaps(other)) {
            types.push(ty);
        }
    }

    types
}

fn parse<'a>(cx: &Ctxt, input: &'a DeriveInput) -> Model<'a> {
    let ident = &input.ident;

    for attr in super::attributes(&input.attrs, "source") {
        let kind = super::kind(&input.data);
        let message = format!("#[source] has to be on the variants, not the {kind}");
        cx.error(attr, &message);
    }

    let mut variants = Vec::new();
    let mut types = HashMap::new();

    let parsed = match &input.data {
        Data::Enum(data) => data.variants.iter().collect(),
        _ => {
            cx.error(ident, "a source has to be an enum");
            Vec::new()
        }
    };

    for variant in parsed {
        // Otherwise it has been reported, and there are more variants.
        let Ok(mut parsed) = parse_variant(cx, variant) else {
            continue;
        };

        let Variant { name, ty, options } = &mut parsed;

        if let Convert::Yes = options.from {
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
                // The first one is converted already.
                options.from = Convert::No;
            } else {
                types.insert(written, *name);
            }
        }

        variants.push(parsed);
    }

    Model {
        ident,
        generics: &input.generics,
        variants,
    }
}

/// This fails if it's unclear what the type of the variant is.
fn parse_variant<'a>(cx: &Ctxt, variant: &'a syn::Variant) -> Result<Variant<'a>, ContextError> {
    let name = &variant.ident;
    let mut options = parse_options(cx, &variant.attrs);
    let mut is_clear = true;

    for field in &variant.fields {
        for attr in super::attributes(&field.attrs, "source") {
            cx.error(attr, "#[source] has to be on the variant, not its field");
            is_clear = false;
        }
    }

    let mut fields = variant.fields.iter();

    let field = match (fields.next(), fields.next()) {
        (Some(field), None) => Some(field),
        _ => None,
    };

    let ty = match (field, &variant.fields) {
        (Some(field), Fields::Unnamed(..)) => &field.ty,
        (field, _) => {
            let error = cx.error(name, "a source variant must have exactly one unnamed field");
            is_clear = false;
            // The type of a single named field is still known.
            &field.ok_or(error)?.ty
        }
    };

    if let (Convert::Yes, false) = (&options.from, is_clear) {
        options.from = Convert::Unclear;
    }

    Ok(Variant { name, ty, options })
}

/// Parse the options in all of the `#[source(..)]` attributes on a variant.
fn parse_options(cx: &Ctxt, attrs: &[Attribute]) -> Options {
    const EXPECTED: &str = "expected one of `debug`, `display`, or `no_from`";

    let mut debug = false;
    let mut display = false;
    let mut no_from = false;
    let mut is_clear = true;

    for attr in super::attributes(attrs, "source") {
        let Some(list) = super::arguments(attr) else {
            let message = "expected options in parentheses, as in #[source(debug)]";
            cx.error(attr, message);
            is_clear = false;
            continue;
        };

        for (option, comma) in split(list.tokens.clone()) {
            if option.is_empty() {
                cx.error(comma, EXPECTED);
                is_clear = false;
                continue;
            }

            let name = syn::parse2::<Ident>(option.clone()).map(|ident| ident.to_string());

            let (seen, other) = match name.as_deref() {
                Ok("debug") => (&mut debug, display),
                Ok("display") => (&mut display, debug),
                Ok("no_from") => (&mut no_from, false),
                _ => {
                    cx.error(option, EXPECTED);
                    is_clear = false;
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

    Options {
        kind: match (debug, display) {
            (true, _) => Kind::Debug,
            (_, true) => Kind::Display,
            _ => Kind::Error,
        },
        from: match (no_from, is_clear) {
            (true, _) => Convert::No,
            (false, true) => Convert::Yes,
            (false, false) => Convert::Unclear,
        },
    }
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
