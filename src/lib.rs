//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/because-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/because)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/because.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/because)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-because-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/because)
//! [<img alt="manual" src="https://img.shields.io/badge/manual-because-2b4c7e?style=for-the-badge&logo=mdbook&logoColor=white" height="20">](https://udoprog.github.io/because/#/manual/)
//!
//! **Errors that know what failed, and why.**
//!
//! An error has two parts: a *message* that says what you were doing, and a
//! *source* that says what went wrong underneath. `because` keeps them as
//! separate types so any message can pair with any source. You declare each
//! operation once, declare each kind of cause once, and attach the message
//! right where a call can fail.
//!
//! Where [`anyhow`] is a dynamic container for any error chain in applications,
//! `because` mimics that pattern statically so it is suitable for libraries:
//! you declare your messages and causes as concrete types, attach context with
//! `.context(...)`, and keep your internal variants private behind a single
//! typed `Error`.
//!
//! **[Visit the site][site]** for a tour, or **[read the manual][manual]** for
//! the full guide.
//!
//! <br>
//!
//! ## How it works
//!
//! You declare three small types and derive the traits around them:
//!
//! * [`Error`] is the error struct your functions return, holding a `message`
//!   and an optional `source`.
//! * [`Message`] is an enum (or struct) describing what the library was doing
//!   when a failure occurred—carrying context like a path, key, or input value
//!   while leaving the underlying reason to [`Source`].
//! * [`Source`] is an enum with one variant for each underlying cause.
//!
//! Then import [`Context`] to attach messages to any [`Result`] or [`Option`]:
//!
//! ```
//! use std::path::Path;
//! use because::Context;
//!
//! mod error {
//!     use std::io;
//!     use std::num::ParseIntError;
//!     use std::path::PathBuf;
//!
//!     #[derive(because::Error)]
//!     pub struct Error {
//!         message: Message,
//!         source: Option<Box<Source>>,
//!     }
//!
//!     #[derive(because::Message)]
//!     pub(crate) enum Message {
//!         #[message("Reading {path}")]
//!         Reading { path: PathBuf },
//!         #[message("Missing port")]
//!         MissingPort,
//!         #[message("Parsing port {0:?}")]
//!         ParsingPort(String),
//!     }
//!
//!     #[derive(Debug, because::Source)]
//!     enum Source {
//!         Io(io::Error),
//!         ParseInt(ParseIntError),
//!     }
//! }
//!
//! use error::{Error, Message};
//!
//! fn read_port(path: &Path) -> Result<u16, Error> {
//!     let config = std::fs::read_to_string(path)
//!         .with_context(|| Message::Reading { path: path.to_owned() })?;
//!     parse_port(&config)
//! }
//!
//! fn parse_port(config: &str) -> Result<u16, Error> {
//!     let port = config
//!         .trim()
//!         .strip_prefix("port=")
//!         .context(Message::MissingPort)?;
//!     port.parse()
//!         .with_context(|| Message::ParsingPort(port.to_owned()))
//! }
//!
//! let error = parse_port("port=http").unwrap_err();
//! assert_eq!(error.to_string(), "Parsing port \"http\"");
//!
//! let source = std::error::Error::source(&error).unwrap();
//! assert_eq!(source.to_string(), "invalid digit found in string");
//!
//! let error = parse_port("").unwrap_err();
//! assert_eq!(error.to_string(), "Missing port");
//! assert!(std::error::Error::source(&error).is_none());
//!
//! let error = read_port(Path::new("does/not/exist")).unwrap_err();
//! assert_eq!(error.to_string(), "Reading does/not/exist");
//! assert!(std::error::Error::source(&error).is_some());
//! ```
//!
//! `Error` is public while `Message` and `Source` stay private to your crate,
//! leaving you free to change them without breaking callers.
//!
//! <br>
//!
//! ## Chaining errors
//!
//! An error can reference itself in `Source` (with a boxed `source` field) so
//! higher-level functions can wrap lower-level `Result<T, Error>` calls with
//! `.context(...)`. This builds multi-layer error chains like [`anyhow`], while
//! keeping the entire chain statically typed:
//!
//! ```
//! use std::error::Error as _;
//! use std::io;
//! use std::path::{Path, PathBuf};
//! use because::Context;
//!
//! #[derive(because::Error)]
//! pub struct Error {
//!     message: Message,
//!     source: Option<Box<Source>>,
//! }
//!
//! #[derive(because::Message)]
//! pub(crate) enum Message {
//!     #[message("Starting server")]
//!     StartingServer,
//!     #[message("Reading {0}")]
//!     Reading(PathBuf),
//! }
//!
//! #[derive(Debug, because::Source)]
//! enum Source {
//!     Io(io::Error),
//!     Nested(Error),
//! }
//!
//! fn read_config(path: &Path) -> Result<String, Error> {
//!     std::fs::read_to_string(path).with_context(|| Message::Reading(path.to_owned()))
//! }
//!
//! fn start() -> Result<(), Error> {
//!     let _config = read_config(Path::new("does/not/exist")).context(Message::StartingServer)?;
//!     Ok(())
//! }
//!
//! let error = start().unwrap_err();
//! assert_eq!(error.to_string(), "Starting server");
//!
//! let inner = error.source().unwrap();
//! assert_eq!(inner.to_string(), "Reading does/not/exist");
//! assert!(inner.source().unwrap().is::<io::Error>());
//! ```
//!
//! <br>
//!
//! ## Errors without a source
//!
//! An error doesn't need a `source` field at all. Every `Error` implements
//! `From<Message>`, so you can construct one directly from a message:
//!
//! ```
//! #[derive(because::Error)]
//! struct Error {
//!     message: Message,
//! }
//!
//! #[derive(because::Message)]
//! enum Message {
//!     #[message("Expected {expected} bytes, got {actual}")]
//!     BadLength { expected: usize, actual: usize },
//! }
//!
//! fn check(bytes: &[u8]) -> Result<(), Error> {
//!     if bytes.len() != 4 {
//!         return Err(Error::from(Message::BadLength {
//!             expected: 4,
//!             actual: bytes.len(),
//!         }));
//!     }
//!
//!     Ok(())
//! }
//!
//! assert_eq!(check(b"abc").unwrap_err().to_string(), "Expected 4 bytes, got 3");
//! ```
//!
//! <br>
//!
//! ## Causes that don't implement `Error`
//!
//! Some failure types only implement `Debug` or `Display`. Mark the variant
//! with `#[source(debug)]` or `#[source(display)]` to report them through that
//! trait without allocating:
//!
//! ```
//! use because::Context;
//!
//! #[derive(Debug)]
//! struct Code(u32);
//!
//! #[derive(because::Error)]
//! struct Error {
//!     message: Message,
//!     source: Option<Source>,
//! }
//!
//! #[derive(because::Message)]
//! enum Message {
//!     #[message("Calling device")]
//!     Calling,
//! }
//!
//! #[derive(Debug, because::Source)]
//! enum Source {
//!     #[source(debug)]
//!     Code(Code),
//!     #[source(display)]
//!     Text(String),
//! }
//!
//! let result: Result<(), Code> = Err(Code(42));
//! let error = result.context(Message::Calling).unwrap_err();
//!
//! let source = std::error::Error::source(&error).unwrap();
//! assert_eq!(source.to_string(), "Code(42)");
//! ```
//!
//! <br>
//!
//! ## Features
//!
//! * `std` (default) — formats `Path` and `PathBuf` fields in messages without
//!   calling [`Path::display`]. Enables `alloc`.
//! * `alloc` — allows `source: Option<Box<Source>>` to keep the error small on
//!   the stack.
//!
//! Without default features, the crate is `#![no_std]` and requires no
//! allocator.
//!
//! [`anyhow`]: https://docs.rs/anyhow
//! [`Error`]: macro@Error
//! [`Message`]: macro@Message
//! [`Path::display`]: https://doc.rust-lang.org/std/path/struct.Path.html#method.display
//! [`Source`]: macro@Source
//! [manual]: https://udoprog.github.io/because/#/manual/
//! [site]: https://udoprog.github.io/because/

#![no_std]
#![deny(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[allow(missing_docs)]
mod private;

include!(concat!(env!("OUT_DIR"), "/private.rs"));

#[doc(inline)]
pub use because_macros::{Error, Message, Source};

use self::private::{Because, Message};

/// Attach a message to a [`Result`] or [`Option`], turning a failure into your
/// error type.
///
/// * On [`Result<T, E>`], an `Err(e)` becomes the error's `source`. The
///   [`Source`] enum must have a variant that accepts `E`.
/// * On [`Option<T>`], [`None`] becomes an error with no source.
///
/// The returned error type is whichever struct uses `M` as its message field in
/// `#[derive(because::Error)]`.
///
/// [`Error`]: macro@Error
/// [`Source`]: macro@Source
///
/// # Examples
///
/// ```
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
///     #[message("Decoding name")]
///     DecodingName,
///     #[message("Missing name")]
///     MissingName,
/// }
///
/// #[derive(Debug, because::Source)]
/// enum Source {
///     Utf8(core::str::Utf8Error),
/// }
///
/// fn name(bytes: Option<&[u8]>) -> Result<&str, Error> {
///     let bytes = bytes.context(Message::MissingName)?;
///     core::str::from_utf8(bytes).context(Message::DecodingName)
/// }
///
/// assert_eq!(name(Some(b"John")).unwrap(), "John");
/// assert_eq!(name(None).unwrap_err().to_string(), "Missing name");
/// assert_eq!(name(Some(b"\xff")).unwrap_err().to_string(), "Decoding name");
/// ```
pub trait Context<T, M>
where
    M: Message,
{
    /// Attach `message` if this value is `Err` or `None`.
    ///
    /// `message` is evaluated eagerly even when the operation succeeds. If
    /// constructing it allocates or does real work, use
    /// [`with_context`][Context::with_context] instead.
    ///
    /// # Examples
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
    ///     #[message("Missing port")]
    ///     MissingPort,
    ///     #[message("Parsing port")]
    ///     ParsingPort,
    /// }
    ///
    /// #[derive(Debug, because::Source)]
    /// enum Source {
    ///     ParseInt(ParseIntError),
    /// }
    ///
    /// fn port(port: Option<&str>) -> Result<u16, Error> {
    ///     let port = port.context(Message::MissingPort)?;
    ///     port.parse().context(Message::ParsingPort)
    /// }
    ///
    /// assert_eq!(port(Some("80")).unwrap(), 80);
    ///
    /// let error = port(None).unwrap_err();
    /// assert_eq!(error.to_string(), "Missing port");
    /// assert!(error.source().is_none());
    ///
    /// let error = port(Some("http")).unwrap_err();
    /// assert_eq!(error.to_string(), "Parsing port");
    /// assert!(error.source().unwrap().is::<ParseIntError>());
    /// ```
    fn context(self, message: M) -> Result<T, M::Error>;

    /// Like [`context`][Context::context], but only runs `message` if the
    /// operation failed.
    ///
    /// # Examples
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
    ///     #[message("Missing {0}")]
    ///     Missing(String),
    ///     #[message("Parsing {0}")]
    ///     Parsing(String),
    /// }
    ///
    /// #[derive(Debug, because::Source)]
    /// enum Source {
    ///     ParseInt(ParseIntError),
    /// }
    ///
    /// fn number(value: Option<&str>, name: &str) -> Result<u16, Error> {
    ///     let value = value.with_context(|| Message::Missing(name.to_owned()))?;
    ///     value.parse().with_context(|| Message::Parsing(name.to_owned()))
    /// }
    ///
    /// assert_eq!(number(Some("80"), "port").unwrap(), 80);
    ///
    /// let error = number(None, "port").unwrap_err();
    /// assert_eq!(error.to_string(), "Missing port");
    /// assert!(error.source().is_none());
    ///
    /// let error = number(Some("http"), "port").unwrap_err();
    /// assert_eq!(error.to_string(), "Parsing port");
    /// assert!(error.source().unwrap().is::<ParseIntError>());
    /// ```
    fn with_context<F>(self, message: F) -> Result<T, M::Error>
    where
        F: FnOnce() -> M;
}

impl<T, E, M, R> Context<T, M> for Result<T, E>
where
    M: Because<E, R> + Message<Error = R>,
{
    #[inline]
    fn context(self, message: M) -> Result<T, M::Error> {
        match self {
            Ok(value) => Ok(value),
            Err(error) => Err(message.because(error)),
        }
    }

    #[inline]
    fn with_context<F>(self, message: F) -> Result<T, M::Error>
    where
        F: FnOnce() -> M,
    {
        match self {
            Ok(value) => Ok(value),
            Err(error) => Err(message().because(error)),
        }
    }
}

impl<T, M> Context<T, M> for Option<T>
where
    M: Message,
{
    #[inline]
    fn context(self, message: M) -> Result<T, M::Error> {
        match self {
            Some(value) => Ok(value),
            None => Err(message.into_error()),
        }
    }

    #[inline]
    fn with_context<F>(self, message: F) -> Result<T, M::Error>
    where
        F: FnOnce() -> M,
    {
        match self {
            Some(value) => Ok(value),
            None => Err(message().into_error()),
        }
    }
}
