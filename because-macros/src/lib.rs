//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/because-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/because)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/because-macros.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/because-macros)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-because--macros-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/because-macros)
//!
//! Procedural macros for [`because`]. Use them through that crate rather than
//! depending on this one directly.
//!
//! See the [site](https://udoprog.github.io/because/) and
//! [manual](https://udoprog.github.io/because/#/manual/) for documentation.
//!
//! [`because`]: https://docs.rs/because

#![deny(missing_docs)]

use proc_macro2::{Punct, Span, TokenStream, TokenTree};
use quote::quote;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Generics, MacroDelimiter, Meta, MetaList, Type, WhereClause,
};

use self::ctxt::{ContextError, Ctxt};

mod ctxt;
mod dummy;
mod error;
mod field;
mod format;
mod leaf;
mod message;
mod placeholder;
mod source;

/// Derive the error struct itself. See the [crate documentation] and
/// [manual](https://udoprog.github.io/because/#/manual/errors) for a walkthrough.
///
/// Apply this to a struct with named fields, or see [below] for an enum or a
/// struct with a message of its own:
///
/// * `message` holds what you were doing — any type implementing `Display`,
///   usually deriving [`Message`]. Mark it with `#[error(boxed)]` to store it as
///   `Box<Message>`.
/// * `source` holds the optional cause as `Option<Source>` or
///   `Option<Box<Source>>`, where `Source` derives [`Source`]. Omit it for
///   errors that never wrap another error.
/// * Any extra fields are filled in with [`Default::default()`].
///
/// If you want different field names, mark them with `#[message]` and
/// `#[source]`. Each attribute takes no arguments and can appear at most once.
///
/// `#[error(boxed)]` only changes how the message is stored: `From` and
/// [`Context`] still take the message itself, never the box. The type has to be
/// written out as `Box<Message>`, since this is where the derive finds the
/// message. A box without the attribute is an error.
///
/// Generic parameters, `where` clauses, and field default values are not
/// supported.
///
/// The derive implements `Display`, `Debug`, [`core::error::Error`], and
/// `From<Message>`, and wires `Message` up to [`Context`]. Because the message
/// type determines which error `.context()` returns, a message type can belong
/// to at most one error struct.
///
/// `{}` displays only the message. `{:#}` displays the message and then every
/// cause, separated by `: `, like `anyhow` does. Each of them is formatted with
/// `{}`.
///
/// `{:?}` is a report, which is what `.unwrap()`, `.expect()` and returning an
/// error from `main` print. It's laid out like `anyhow` does: the message as it
/// is displayed, then if there is a source, a blank line, `Caused by:`, and
/// every cause formatted with `{}` on a line of its own, indented by four
/// spaces. More than one cause are numbered from `0`. `{:#?}` formats the
/// struct and its fields instead, with the message quoted as a string.
///
/// # Examples
///
/// The fields are found by their names:
///
/// ```
/// use std::error::Error as _;
/// use std::num::ParseIntError;
///
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Source>,
/// }
///
/// #[derive(because::Message)]
/// enum Message {
///     #[message("Parsing port")]
///     ParsingPort,
/// }
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     ParseInt(ParseIntError),
/// }
///
/// fn port(string: &str) -> Result<u16, Error> {
///     string.parse().context(Message::ParsingPort)
/// }
///
/// assert_eq!(port("80").unwrap(), 80);
///
/// let error = port("http").unwrap_err();
/// assert_eq!(error.to_string(), "Parsing port");
/// assert_eq!(error.source().unwrap().to_string(), "invalid digit found in string");
/// ```
///
/// The causes are displayed with `{:#}`:
///
/// ```
/// # use std::num::ParseIntError;
/// #
/// # use because::Context;
/// #
/// # #[derive(because::Error)]
/// # struct Error {
/// #     message: Message,
/// #     source: Option<Source>,
/// # }
/// #
/// # #[derive(because::Message)]
/// # #[message("Parsing port")]
/// # struct Message;
/// #
/// # #[derive(Debug, because::Source)]
/// # enum Source {
/// #     ParseInt(ParseIntError),
/// # }
/// #
/// let error = "http".parse::<u16>().context(Message).unwrap_err();
/// assert_eq!(format!("{error}"), "Parsing port");
/// assert_eq!(format!("{error:#}"), "Parsing port: invalid digit found in string");
///
/// let error = Error::from(Message);
/// assert_eq!(format!("{error:#}"), "Parsing port");
/// ```
///
/// `{:?}` reports the message and its causes on lines of their own, and
/// `{:#?}` shows the fields:
///
/// ```
/// # use std::num::ParseIntError;
/// #
/// # use because::Context;
/// #
/// # #[derive(because::Error)]
/// # struct Error {
/// #     message: Message,
/// #     source: Option<Source>,
/// # }
/// #
/// # #[derive(because::Message)]
/// # #[message("Parsing port")]
/// # struct Message;
/// #
/// # #[derive(Debug, because::Source)]
/// # enum Source {
/// #     ParseInt(ParseIntError),
/// # }
/// #
/// let error = "http".parse::<u16>().context(Message).unwrap_err();
///
/// assert_eq!(
///     format!("{error:?}"),
///     "Parsing port
///
/// Caused by:
///     invalid digit found in string"
/// );
///
/// assert_eq!(
///     format!("{error:#?}"),
///     r#"Error {
///     message: "Parsing port",
///     source: Some(
///         ParseInt(
///             ParseIntError {
///                 kind: InvalidDigit,
///             },
///         ),
///     ),
/// }"#
/// );
/// ```
///
/// With more than one cause, they are numbered:
///
/// ```text
/// Starting server
///
/// Caused by:
///     0: Reading config.toml
///     1: No such file or directory (os error 2)
/// ```
///
/// Boxing the source keeps the error small, and requires the `alloc` feature.
/// Nothing else changes:
///
/// ```
/// # use std::error::Error as _;
/// # use std::num::ParseIntError;
/// #
/// # use because::Context;
/// #
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Box<Source>>,
/// }
/// #
/// # #[derive(because::Message)]
/// # #[message("Parsing port")]
/// # struct Message;
/// #
/// # #[derive(Debug, because::Source)]
/// # enum Source {
/// #     ParseInt(ParseIntError),
/// # }
///
/// let error = "http".parse::<u16>().context(Message).unwrap_err();
/// assert!(error.source().unwrap().is::<ParseIntError>());
/// ```
///
/// An error is at least as large as the largest variant of its message. If that
/// is too much, which clippy reports as [`result_large_err`], then the message can
/// be boxed too. It's marked with `#[error(boxed)]`, and is still used without the
/// box:
///
/// ```
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     #[error(boxed)]
///     message: Box<Message>,
/// }
///
/// #[derive(because::Message)]
/// enum Message {
///     #[message("Missing {0}")]
///     Missing(&'static str),
///     #[message("Copying {from} to {to} as {user}")]
///     Copying { from: String, to: String, user: String },
/// }
///
/// assert!(size_of::<Error>() < size_of::<Message>());
///
/// let error = None::<u32>.context(Message::Missing("port")).unwrap_err();
/// assert_eq!(error.to_string(), "Missing port");
/// assert!(matches!(*error.message, Message::Missing("port")));
///
/// let error = Error::from(Message::Copying {
///     from: String::from("a"),
///     to: String::from("b"),
///     user: String::from("root"),
/// });
/// assert_eq!(error.to_string(), "Copying a to b as root");
/// ```
///
/// It can't be left out:
///
/// ```compile_fail
/// #[derive(because::Error)]
/// struct Error {
///     message: Box<Message>,
/// }
///
/// #[derive(because::Message)]
/// #[message("Failed")]
/// struct Message;
/// ```
///
/// Fields with other names are marked, and the remaining ones get their default
/// value:
///
/// ```
/// use std::error::Error as _;
/// use std::str::Utf8Error;
///
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     #[message]
///     operation: Operation,
///     #[source]
///     cause: Option<Cause>,
///     retries: u32,
/// }
///
/// #[derive(because::Message)]
/// #[message("Decoding name")]
/// struct Operation;
///
/// #[derive(Debug, because::Source)]
/// enum Cause {
///     Utf8(Utf8Error),
/// }
///
/// let mut error = std::str::from_utf8(b"\xff").context(Operation).unwrap_err();
/// assert_eq!(error.to_string(), "Decoding name");
/// assert!(error.source().unwrap().is::<Utf8Error>());
/// assert_eq!(error.retries, 0);
///
/// error.retries += 1;
/// assert_eq!(error.retries, 1);
/// ```
///
/// An error without a source is built from its message, using either `From` or
/// `?`:
///
/// ```
/// use std::error::Error as _;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
/// }
///
/// #[derive(because::Message)]
/// #[message("Not a multiple of four")]
/// struct Message;
///
/// fn check(len: usize) -> Result<(), Error> {
///     if len % 4 != 0 {
///         Err(Message)?;
///     }
///
///     Ok(())
/// }
///
/// assert!(check(8).is_ok());
///
/// let error = check(7).unwrap_err();
/// assert_eq!(error.to_string(), "Not a multiple of four");
/// assert!(error.source().is_none());
///
/// assert_eq!(Error::from(Message).to_string(), "Not a multiple of four");
/// ```
///
/// # Errors with a message of their own
///
/// An enum with `#[message("...")]` on every variant, or a struct with one on
/// itself, is an error which is its own message. It's for errors that callers
/// `match` on and that have nothing underneath them. The messages are written as
/// for [`Message`] (where thiserror has `#[error("...")]`), and there is no
/// source, so `source()` always returns `None`.
///
/// The derive implements `Display`, `Debug` and [`core::error::Error`], so
/// `Debug` isn't derived as well. `{}`, `{:#}` and `{:?}` display the message,
/// and `{:#?}` shows the variant and its fields:
///
/// ```
/// use std::error::Error as _;
///
/// #[derive(PartialEq, because::Error)]
/// enum Invalid {
///     #[message("Must be at least {min} characters")]
///     TooShort { min: usize },
///     #[message("An email is required")]
///     EmailRequired,
/// }
///
/// fn validate(password: &str) -> Result<(), Invalid> {
///     if password.len() < 8 {
///         return Err(Invalid::TooShort { min: 8 });
///     }
///
///     Ok(())
/// }
///
/// let error = validate("short").unwrap_err();
/// assert!(error == Invalid::TooShort { min: 8 });
/// assert_eq!(error.to_string(), "Must be at least 8 characters");
/// assert_eq!(format!("{error:?}"), "Must be at least 8 characters");
/// assert_eq!(format!("{error:#?}"), "TooShort {\n    min: 8,\n}");
/// assert!(error.source().is_none());
///
/// assert_eq!(Invalid::EmailRequired.to_string(), "An email is required");
/// ```
///
/// Such an error can be the source of another one:
///
/// ```
/// use because::Context;
///
/// #[derive(because::Error)]
/// #[message("Timed out after {seconds}s")]
/// struct TimedOut {
///     seconds: u64,
/// }
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Source>,
/// }
///
/// #[derive(because::Message)]
/// #[message("Connecting")]
/// struct Message;
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     TimedOut(TimedOut),
/// }
///
/// let error = Err::<(), _>(TimedOut { seconds: 3 }).context(Message).unwrap_err();
/// assert_eq!(format!("{error:#}"), "Connecting: Timed out after 3s");
/// ```
///
/// It has no source, so `#[source]` or a field called `source` is an error. So
/// is a field called `message` in a struct with a message of its own:
///
/// ```compile_fail
/// #[derive(because::Error)]
/// enum Error {
///     #[message("Reading config")]
///     Reading { source: std::io::Error },
/// }
/// ```
///
/// It isn't a message, so it can't be given to [`Context`]:
///
/// ```compile_fail
/// use because::Context;
///
/// #[derive(because::Error)]
/// #[message("Closed")]
/// struct Closed;
///
/// let _ = None::<u32>.context(Closed);
/// ```
///
/// [below]: #errors-with-a-message-of-their-own
/// [crate documentation]: https://docs.rs/because
/// [`Context`]: https://docs.rs/because/latest/because/trait.Context.html
/// [`core::error::Error`]: https://doc.rust-lang.org/core/error/trait.Error.html
/// [`Default::default()`]: https://doc.rust-lang.org/core/default/trait.Default.html#tymethod.default
/// [`Message`]: macro@Message
/// [`result_large_err`]: https://rust-lang.github.io/rust-clippy/stable/index.html#result_large_err
/// [`Source`]: macro@Source
#[proc_macro_derive(Error, attributes(error, message, source))]
pub fn derive_error(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    derive(input, error::expand)
}

/// Derive `Display` for a message type. See the [crate documentation] and
/// [manual](https://udoprog.github.io/because/#/manual/messages) for a
/// walkthrough.
///
/// Messages should provide context about what the library was doing when an
/// error occurred—along with relevant inputs like a path, key, or value—leaving
/// the underlying reason to [`Source`]. Short action phrases such as
/// `"Reading {path}"` or `"Parsing port {0:?}"` compose cleanly in multi-layer
/// error chains; when an error has no source, state the condition directly
/// (such as `"Missing header"`).
///
/// Put `#[message("...")]` on every variant of an enum, or on a struct itself.
/// The format string works like [`format!`] and reads the fields directly:
///
/// * `{name}` formats the named field `name`.
/// * `{0}`, `{1}`, ... format unnamed fields by position.
/// * `{}` formats the next unnamed field, starting from `0`.
///
/// All [`std::fmt`] specifiers work (such as `{0:?}` and `{name:>width$}`), and
/// unreferenced fields don't need to implement `Display` or `Debug`.
///
/// With the `std` feature, a field of type [`Path`], [`PathBuf`], or a
/// reference or smart pointer to one is formatted automatically with
/// [`Path::display`].
///
/// Extra expressions can be passed after the format string, referring to fields
/// with `.name` or `.0` (for example `.name.len()` or `max(.0, .1)`):
///
/// * A named argument (`len = .0.len()`) is referenced as `{len}` and shadows a
///   field with the same name.
/// * Positional arguments are used by `{}`, which then stops referring to
///   fields. On unnamed fields, `{0}` cannot be used alongside positional
///   arguments.
///
/// Generic parameters and `where` clauses are not supported.
///
/// # Examples
///
/// An enum has one message for each variant:
///
/// ```
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
/// }
///
/// #[derive(because::Message)]
/// enum Message {
///     #[message("Missing header")]
///     MissingHeader,
///     #[message("Missing key {0:?} in section {1}")]
///     MissingKey(&'static str, u32),
///     #[message("Missing byte at {offset:#x}")]
///     MissingByte { offset: usize },
/// }
///
/// fn byte(bytes: &[u8], offset: usize) -> Result<u8, Error> {
///     bytes.get(offset).copied().context(Message::MissingByte { offset })
/// }
///
/// assert_eq!(byte(b"abc", 1).unwrap(), b'b');
/// assert_eq!(byte(b"abc", 16).unwrap_err().to_string(), "Missing byte at 0x10");
///
/// assert_eq!(Message::MissingHeader.to_string(), "Missing header");
///
/// let message = Message::MissingKey("name", 2);
/// assert_eq!(message.to_string(), "Missing key \"name\" in section 2");
/// ```
///
/// A struct has a single one:
///
/// ```
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: MissingUser,
/// }
///
/// #[derive(because::Message)]
/// #[message("Missing user {id}")]
/// struct MissingUser {
///     id: u32,
/// }
///
/// let error = None::<&str>.context(MissingUser { id: 42 }).unwrap_err();
/// assert_eq!(error.to_string(), "Missing user 42");
/// ```
///
/// Unnamed fields can be used in order, by number, or both. The width and the
/// precision can be fields too:
///
/// ```
/// #[derive(because::Message)]
/// enum Message {
///     #[message("Copying {} to {}")]
///     Copying(&'static str, &'static str),
///     #[message("Replacing {1} with {0}")]
///     Replacing(&'static str, &'static str),
///     #[message("Padding {0:0>1$}")]
///     Padding(u32, usize),
/// }
///
/// assert_eq!(Message::Copying("a", "b").to_string(), "Copying a to b");
/// assert_eq!(Message::Replacing("a", "b").to_string(), "Replacing b with a");
/// assert_eq!(Message::Padding(7, 3).to_string(), "Padding 007");
/// ```
///
/// Paths are displayed like any other field, and only need `display()` in the
/// arguments:
///
/// ```
/// use std::path::{Path, PathBuf};
///
/// #[derive(because::Message)]
/// enum Message {
///     #[message("Reading {0}")]
///     Reading(PathBuf),
///     #[message("Writing {path}")]
///     Writing { path: &'static Path },
///     #[message("Creating {name}", name = .0.with_extension("txt").display())]
///     Creating(PathBuf),
/// }
///
/// let message = Message::Reading(PathBuf::from("a.txt"));
/// assert_eq!(message.to_string(), "Reading a.txt");
///
/// let message = Message::Writing { path: Path::new("b.txt") };
/// assert_eq!(message.to_string(), "Writing b.txt");
///
/// let message = Message::Creating(PathBuf::from("c"));
/// assert_eq!(message.to_string(), "Creating c.txt");
/// ```
///
/// Arguments can be any expression, and use the fields and whatever is in scope:
///
/// ```
/// const MAX: usize = 4;
///
/// #[derive(because::Message)]
/// enum Message {
///     #[message("Sending {} bytes", .0.len())]
///     Sending(Vec<u8>),
///     #[message("Sending {len} bytes to {0}", len = .1.len())]
///     SendingTo(&'static str, Vec<u8>),
///     #[message("Expected at most {max} bytes, but got {}", .actual, max = MAX)]
///     TooLong { actual: usize },
/// }
///
/// assert_eq!(Message::Sending(vec![1, 2]).to_string(), "Sending 2 bytes");
///
/// let message = Message::SendingTo("server", vec![1, 2]);
/// assert_eq!(message.to_string(), "Sending 2 bytes to server");
///
/// let message = Message::TooLong { actual: 5 };
/// assert_eq!(message.to_string(), "Expected at most 4 bytes, but got 5");
/// ```
///
/// A placeholder that doesn't refer to anything is an error:
///
/// ```compile_fail
/// #[derive(because::Message)]
/// #[message("Copying {} to {}")]
/// struct Copying(&'static str);
/// ```
///
/// [crate documentation]: https://docs.rs/because
/// [`format!`]: https://doc.rust-lang.org/std/macro.format.html
/// [`Path`]: https://doc.rust-lang.org/std/path/struct.Path.html
/// [`Path::display`]: https://doc.rust-lang.org/std/path/struct.Path.html#method.display
/// [`PathBuf`]: https://doc.rust-lang.org/std/path/struct.PathBuf.html
/// [`Source`]: macro@Source
/// [`std::fmt`]: https://doc.rust-lang.org/std/fmt/index.html
#[proc_macro_derive(Message, attributes(message))]
pub fn derive_message(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    derive(input, message::expand)
}

/// Derive the underlying causes an error can wrap. See the [crate
/// documentation] and
/// [manual](https://udoprog.github.io/because/#/manual/sources) for a
/// walkthrough.
///
/// Apply this to an enum where every variant has a single unnamed field. The
/// derive implements `From<T>` for each variant so `.context(...)` can convert
/// errors into your `Source` automatically.
///
/// By default, each wrapped type must implement [`core::error::Error`], or be a
/// `Box<dyn Error>` (also with `+ Send` or `+ Send + Sync`). You can customize a
/// variant with `#[source(...)]`:
///
/// * `#[source(debug)]` reports the value via `Debug`.
/// * `#[source(display)]` reports the value via `Display`.
/// * `#[source(deref)]` reports the error the value dereferences to, which is
///   `dyn Error`, also with `+ Send` or `+ Send + Sync`. This is for types like
///   `anyhow::Error` and `eyre::Report`, which don't implement `Error`
///   themselves.
/// * `#[source(no_from)]` skips generating `From`, allowing multiple variants
///   with the same inner type.
///
/// `no_from` can be combined with `debug`, `display` or `deref` in one attribute
/// (`#[source(debug, no_from)]`) or across separate attributes. Only one of
/// `debug`, `display` and `deref` can be used, and each option can appear at
/// most once per variant.
///
/// A type written as a qualified path which is resolved by an `impl` in another
/// crate, such as `<u8 as core::str::FromStr>::Err`, fails with E0119, a
/// conflict with `impl<T> From<T> for T`. The compiler doesn't look through the
/// path when it checks for overlapping implementations. Name the type directly
/// instead ([`ParseIntError`] here), adding the crate which defines it as a
/// dependency if needed.
///
/// Generic parameters and `where` clauses are not supported.
///
/// # Examples
///
/// The cause is returned by [`Error::source`], and can be downcast to its
/// original type:
///
/// ```
/// use std::error::Error as _;
/// use std::num::{IntErrorKind, ParseFloatError, ParseIntError};
///
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Source>,
/// }
///
/// #[derive(because::Message)]
/// enum Message {
///     #[message("Parsing width")]
///     Width,
///     #[message("Parsing scale")]
///     Scale,
/// }
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     ParseInt(ParseIntError),
///     ParseFloat(ParseFloatError),
/// }
///
/// fn parse(width: &str, scale: &str) -> Result<(u8, f32), Error> {
///     let width = width.parse().context(Message::Width)?;
///     let scale = scale.parse().context(Message::Scale)?;
///     Ok((width, scale))
/// }
///
/// assert_eq!(parse("10", "1.5").unwrap(), (10, 1.5));
///
/// let error = parse("256", "1.5").unwrap_err();
/// let source = error.source().unwrap();
/// let source = source.downcast_ref::<ParseIntError>().unwrap();
/// assert_eq!(source.kind(), &IntErrorKind::PosOverflow);
///
/// let error = parse("10", "big").unwrap_err();
/// assert!(error.source().unwrap().is::<ParseFloatError>());
/// ```
///
/// A boxed `dyn Error`, such as one supplied by a caller, is a source as it is.
/// [`Error::source`] returns the boxed error, so it can still be downcast and
/// its own causes are kept:
///
/// ```
/// use std::error::Error as _;
/// use std::num::ParseIntError;
///
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Source>,
/// }
///
/// #[derive(because::Message)]
/// #[message("Loading key")]
/// struct Message;
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     Other(Box<dyn std::error::Error + Send + Sync>),
/// }
///
/// fn load() -> Result<u32, Box<dyn std::error::Error + Send + Sync>> {
///     Ok("x".parse::<u32>()?)
/// }
///
/// let error = load().context(Message).unwrap_err();
/// assert!(error.source().unwrap().is::<ParseIntError>());
/// assert_eq!(format!("{error:#}"), "Loading key: invalid digit found in string");
/// ```
///
/// Causes which don't implement [`core::error::Error`] use `debug` or `display`:
///
/// ```
/// use std::error::Error as _;
///
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Source>,
/// }
///
/// #[derive(because::Message)]
/// #[message("Calling device")]
/// struct Message;
///
/// #[derive(Debug)]
/// struct Code(u32);
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     #[source(debug)]
///     Code(Code),
///     #[source(display)]
///     Text(String),
/// }
///
/// let error = Err::<(), _>(Code(42)).context(Message).unwrap_err();
/// assert_eq!(error.source().unwrap().to_string(), "Code(42)");
///
/// let text = String::from("device is busy");
/// let error = Err::<(), _>(text).context(Message).unwrap_err();
/// assert_eq!(error.source().unwrap().to_string(), "device is busy");
/// ```
///
/// A type which dereferences to a `dyn Error` uses `deref`. [`Error::source`]
/// returns the error it dereferences to, so its causes are kept, where
/// `display` would only report the outermost message:
///
/// ```
/// use std::error::Error as _;
/// use std::num::ParseIntError;
/// use std::ops::Deref;
///
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Source>,
/// }
///
/// #[derive(because::Message)]
/// #[message("Loading config")]
/// struct Message;
///
/// /// Like `anyhow::Error`, which doesn't implement `Error` itself.
/// #[derive(Debug)]
/// struct Report(Box<dyn std::error::Error + Send + Sync>);
///
/// impl Deref for Report {
///     type Target = dyn std::error::Error + Send + Sync;
///
///     fn deref(&self) -> &Self::Target {
///         &*self.0
///     }
/// }
///
/// #[derive(because::Error)]
/// struct ParseError {
///     message: ParseMessage,
///     source: Option<ParseSource>,
/// }
///
/// #[derive(because::Message)]
/// #[message("Parsing port")]
/// struct ParseMessage;
///
/// #[derive(Debug, because::Source)]
/// enum ParseSource {
///     Int(ParseIntError),
/// }
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     #[source(deref)]
///     Report(Report),
/// }
///
/// fn port(text: &str) -> Result<u16, Report> {
///     let port = text.parse().context(ParseMessage);
///     port.map_err(|error| Report(Box::new(error)))
/// }
///
/// fn load(text: &str) -> Result<u16, Error> {
///     port(text).context(Message)
/// }
///
/// assert_eq!(load("8080").unwrap(), 8080);
///
/// let error = load("http").unwrap_err();
/// assert!(error.source().unwrap().is::<ParseError>());
/// assert_eq!(
///     format!("{error:#}"),
///     "Loading config: Parsing port: invalid digit found in string"
/// );
/// ```
///
/// A variant without `From` is picked by hand:
///
/// ```
/// use std::error::Error as _;
///
/// use because::Context;
///
/// #[derive(because::Error)]
/// struct Error {
///     message: Message,
///     source: Option<Source>,
/// }
///
/// #[derive(because::Message)]
/// #[message("Running script")]
/// struct Message;
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     #[source(display)]
///     Syntax(String),
///     #[source(display, no_from)]
///     Runtime(String),
/// }
///
/// let result = Err::<(), _>(String::from("unexpected `}`"));
/// let error = result.context(Message).unwrap_err();
/// assert!(matches!(error.source, Some(Source::Syntax(_))));
///
/// let result = Err::<(), _>(String::from("out of memory"));
/// let error = result.map_err(Source::Runtime).context(Message).unwrap_err();
/// assert!(matches!(error.source, Some(Source::Runtime(_))));
/// assert_eq!(error.source().unwrap().to_string(), "out of memory");
/// ```
///
/// [crate documentation]: https://docs.rs/because
/// [`core::error::Error`]: https://doc.rust-lang.org/core/error/trait.Error.html
/// [`Error::source`]: https://doc.rust-lang.org/core/error/trait.Error.html#method.source
/// [`ParseIntError`]: https://doc.rust-lang.org/core/num/struct.ParseIntError.html
#[proc_macro_derive(Source, attributes(source))]
pub fn derive_source(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    derive(input, source::expand)
}

/// Writes the code of a derive to the token stream. If anything in the input is
/// wrong, it's reported to the context, and what's written are dummies which
/// keep the compiler from reporting the missing implementations too.
type Expand = fn(&Ctxt, &DeriveInput, &mut TokenStream) -> Result<(), ContextError>;

fn derive(input: proc_macro::TokenStream, expand: Expand) -> proc_macro::TokenStream {
    let cx = Ctxt::default();
    let mut tokens = TokenStream::new();

    match try_derive(&cx, input, expand, &mut tokens) {
        Ok(()) => tokens.into(),
        Err(_) => {
            let mut errors = cx.into_compile_error();
            errors.extend(tokens);
            errors.into()
        }
    }
}

fn try_derive(
    cx: &Ctxt,
    input: proc_macro::TokenStream,
    expand: Expand,
    tokens: &mut TokenStream,
) -> Result<(), ContextError> {
    let input = syn::parse(input).map_err(|error| cx.report(error))?;
    no_generics(cx, &input);
    expand(cx, &input, tokens)
}

fn no_generics(cx: &Ctxt, input: &DeriveInput) {
    // Written out, since `Generics` is printed as nothing if it's empty.
    let Generics {
        lt_token,
        params,
        gt_token,
        where_clause,
    } = &input.generics;

    if lt_token.is_some() {
        cx.error(
            quote!(#lt_token #params #gt_token),
            "generic parameters are not supported",
        );
    }

    if let Some(WhereClause {
        where_token,
        predicates,
    }) = where_clause
    {
        cx.error(
            quote!(#where_token #predicates),
            "`where` clauses are not supported",
        );
    }
}

/// The attributes called `name`. Any others belong to someone else.
fn attributes<'a>(attrs: &'a [Attribute], name: &str) -> impl Iterator<Item = &'a Attribute> {
    attrs.iter().filter(move |attr| {
        let ident = attr.path().get_ident();
        ident.is_some_and(|ident| ident.unraw() == name)
    })
}

/// The tokens in `#[name(..)]`, if there are any.
fn arguments(attr: &Attribute) -> Option<&MetaList> {
    match &attr.meta {
        Meta::List(list) if matches!(list.delimiter, MacroDelimiter::Paren(..)) => {
            Some(list).filter(|list| !list.tokens.is_empty())
        }
        _ => None,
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

/// What an item is called in errors.
fn kind(data: &Data) -> &'static str {
    match data {
        Data::Struct(..) => "struct",
        Data::Enum(..) => "enum",
        Data::Union(..) => "union",
    }
}

/// The span for generated code which is reported at `ty` if it doesn't compile.
/// Names in it resolve like those in `quote!`.
fn located_at(ty: &Type) -> Span {
    Span::call_site().located_at(ty.span())
}
