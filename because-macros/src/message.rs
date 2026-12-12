use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Data, DeriveInput, Error, Fields, LitStr, Result};

/// The contents of a `#[message("...", args...)]` attribute.
struct Format {
    string: LitStr,
    args: TokenStream,
}

impl Parse for Format {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        Ok(Self {
            string: input.parse()?,
            args: input.parse()?,
        })
    }
}

pub(super) fn expand(input: DeriveInput) -> Result<TokenStream> {
    let ident = &input.ident;
    let f = Ident::new("f", Span::mixed_site());

    let body = match &input.data {
        Data::Struct(data) => {
            let arm = arm(&f, ident, quote!(Self), &input.attrs, &data.fields)?;
            quote!(match self { #arm })
        }
        Data::Enum(data) => {
            let mut arms = Vec::new();
            let mut errors =
                super::misplaced(&input.attrs, "message", "the variants, not the enum").err();

            for variant in &data.variants {
                let name = &variant.ident;

                match arm(
                    &f,
                    name,
                    quote!(Self::#name),
                    &variant.attrs,
                    &variant.fields,
                ) {
                    Ok(arm) => arms.push(arm),
                    Err(error) => super::push_error(&mut errors, error),
                }
            }

            if let Some(error) = errors {
                return Err(error);
            }

            if arms.is_empty() {
                quote!(match *self {})
            } else {
                quote!(match self { #(#arms)* })
            }
        }
        Data::Union(..) => {
            return Err(Error::new_spanned(ident, "a message can't be a union"));
        }
    };

    Ok(quote! {
        #[automatically_derived]
        impl ::core::fmt::Display for #ident {
            #[inline]
            #[allow(unused_variables)]
            fn fmt(&self, #f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #body
            }
        }
    })
}

fn arm(
    f: &Ident,
    name: &Ident,
    path: TokenStream,
    attrs: &[Attribute],
    fields: &Fields,
) -> Result<TokenStream> {
    let mut attrs = attrs.iter().filter(|attr| attr.path().is_ident("message"));

    let Some(attr) = attrs.next() else {
        return Err(Error::new(
            name.span(),
            "missing #[message(\"...\")] attribute",
        ));
    };

    if let Some(attr) = attrs.next() {
        return Err(Error::new_spanned(
            attr,
            "duplicate #[message(\"...\")] attribute",
        ));
    }

    for field in fields {
        super::misplaced(
            &field.attrs,
            "message",
            "the variant or struct, not a field",
        )?;
    }

    let Format { string, args } = attr.parse_args()?;

    let pattern = match fields {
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

    Ok(quote!(#path #pattern => ::core::write!(#f, #string #args),))
}
