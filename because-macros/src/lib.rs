//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/because-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/because)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/because-macros.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/because-macros)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-because--macros-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/because-macros)
//!
//! Procedural macros for the [`because`] crate. Use them through that crate.
//!
//! [`because`]: https://docs.rs/because

use proc_macro2::TokenStream;
use syn::{DeriveInput, Error, Result};

mod error;
mod message;
mod source;

/// Derive the error type itself. See the [crate documentation] for an overview.
///
/// This is used on a struct with named fields that you declare:
///
/// * `message` holds the message, a type which implements `Display`. It usually
///   derives [`Message`].
/// * `source` holds the optional cause as either `Option<Source>` or
///   `Option<Box<Source>>`, where `Source` derives [`Source`]. It can be left
///   out for errors that never have one.
/// * Any other field is filled in with [`Default::default()`].
///
/// Fields with other names are picked with the `#[message]` and `#[source]`
/// attributes.
///
/// It implements `Display`, `Debug`, [`core::error::Error`] and `From<Message>`
/// for the struct, and makes the message usable with [`Context`]. Since the
/// message decides which error is built, a message type can belong to only one
/// error.
///
/// [crate documentation]: https://docs.rs/because
/// [`Context`]: https://docs.rs/because/latest/because/trait.Context.html
/// [`Message`]: macro@Message
/// [`Source`]: macro@Source
#[proc_macro_derive(Error, attributes(message, source))]
pub fn derive_error(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    expand(input, error::expand)
}

/// Derive `Display` for a message. See the [crate documentation] for an
/// overview.
///
/// Every variant, or the struct itself, needs a `#[message("...")]` attribute.
/// The format string can refer to named fields by name, and to unnamed ones as
/// `_0`, `_1`, and so on. Format arguments can follow the string, where fields
/// are available as references:
///
/// ```ignore
/// #[message("Sending {} bytes", _0.len())]
/// Sending(Vec<u8>),
/// ```
///
/// [crate documentation]: https://docs.rs/because
#[proc_macro_derive(Message, attributes(message))]
pub fn derive_message(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    expand(input, message::expand)
}

/// Derive the causes an error can have. See the [crate documentation] for an
/// overview.
///
/// This is used on an enum where every variant has a single unnamed field, and
/// implements `From` for each of them. By default the field has to implement
/// [`core::error::Error`]. This can be changed with the `#[source(..)]`
/// attribute on the variant:
///
/// * `#[source(debug)]` reports the cause using its `Debug` implementation.
/// * `#[source(display)]` reports the cause using its `Display` implementation.
/// * `#[source(no_from)]` doesn't implement `From`, which is necessary when more
///   than one variant has the same type.
///
/// [crate documentation]: https://docs.rs/because
#[proc_macro_derive(Source, attributes(source))]
pub fn derive_source(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    expand(input, source::expand)
}

fn expand(
    input: proc_macro::TokenStream,
    f: fn(DeriveInput) -> Result<TokenStream>,
) -> proc_macro::TokenStream {
    let result = syn::parse(input).and_then(|input: DeriveInput| {
        if !input.generics.params.is_empty() {
            return Err(Error::new_spanned(
                input.generics,
                "generic parameters are not supported",
            ));
        }

        f(input)
    });

    result.unwrap_or_else(Error::into_compile_error).into()
}

/// Accumulate an error, so that more than one can be reported at a time.
fn push_error(errors: &mut Option<Error>, error: Error) {
    match errors {
        Some(errors) => errors.combine(error),
        None => *errors = Some(error),
    }
}
