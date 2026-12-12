//! [<img alt="github" src="https://img.shields.io/badge/github-udoprog/because-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/because)
//! [<img alt="crates.io" src="https://img.shields.io/crates/v/because.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/because)
//! [<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-because-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/because)
//!
//! Errors that know what failed, and why.
//!
//! An error has two parts: the *message* says what you were doing, and the
//! *source* says what went wrong. This crate keeps them as separate types, so any
//! message can be combined with any source. You describe each operation once and
//! each kind of cause once, and attach the message where the operation fails.
//!
//! * **Any message, any source.** Opening, reading and writing a file can all fail
//!   with the same `io::Error`, without any of the messages mentioning it.
//! * **Your own types.** The error is a struct you declare, so it can have more
//!   fields and implement `From` for whatever you like.
//! * **Private details.** The error can be public while its messages and sources
//!   stay private, which leaves you free to change them.
//! * **Not only errors.** Types which don't implement [`core::error::Error`] can be
//!   sources too, and a missing [`Option`] is an error without one.
//! * **Paths in messages.** A field can be a `PathBuf`, and is displayed without
//!   having to call [`Path::display`].
//! * **`no_std`**, with or without an allocator.
//!
//! In [`thiserror`] the cause is part of the variant, so every variant that has one
//! carries its own source field, and `#[from]` can only be used for one variant per
//! source type. That is a good fit when callers match on exactly what went wrong,
//! and each variant has a cause of its own. This crate is a better fit when many
//! operations fail for the same few reasons, and what matters is saying which one
//! it was.
//!
//! <br>
//!
//! ## Usage
//!
//! You declare three types, and derive everything that surrounds them:
//!
//! * [`Error`] is the error itself, a struct with a `message` and a `source`.
//! * [`Message`] is an enum with one variant for everything that can fail.
//! * [`Source`] is an enum with one variant for every type of error that can be
//!   the cause.
//!
//! Messages are then attached to a [`Result`] or [`Option`] using the [`Context`]
//! trait:
//!
//! ```
//! use because::Context;
//!
//! mod error {
//!     use std::io;
//!     use std::num::ParseIntError;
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
//!         Reading { path: &'static str },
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
//! fn read_port(path: &'static str) -> Result<u16, Error> {
//!     let config = std::fs::read_to_string(path).context(Message::Reading { path })?;
//!     parse_port(&config)
//! }
//!
//! fn parse_port(config: &str) -> Result<u16, Error> {
//!     let port = config.strip_prefix("port=").context(Message::MissingPort)?;
//!     port.parse().context(Message::ParsingPort(port.to_owned()))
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
//! let error = read_port("does/not/exist").unwrap_err();
//! assert_eq!(error.to_string(), "Reading does/not/exist");
//! assert!(std::error::Error::source(&error).is_some());
//! ```
//!
//! The message and the source are implementation details of the error, so neither of
//! them has to be public.
//!
//! <br>
//!
//! ## Errors without a source
//!
//! A message can be turned directly into an error:
//!
//! ```
//! #[derive(because::Error)]
//! struct Error {
//!     message: Message,
//! }
//!
//! #[derive(because::Message)]
//! enum Message {
//!     #[message("Expected {expected} bytes, but got {actual}")]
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
//! assert_eq!(check(b"abc").unwrap_err().to_string(), "Expected 4 bytes, but got 3");
//! ```
//!
//! <br>
//!
//! ## Sources which are not errors
//!
//! Some types describe a failure without implementing [`core::error::Error`]. Mark
//! them with `#[source(debug)]` or `#[source(display)]` to have them reported using
//! that implementation instead:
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
//! * `std` - Support for displaying paths in messages. Enabled by default, and
//!   enables `alloc`. Without it, the crate is `no_std`.
//! * `alloc` - Support for storing the source as `Option<Box<Source>>`, which keeps
//!   the error small.
//!
//! [`Error`]: macro@Error
//! [`Message`]: macro@Message
//! [`Path::display`]: https://doc.rust-lang.org/std/path/struct.Path.html#method.display
//! [`Source`]: macro@Source
//! [`thiserror`]: https://docs.rs/thiserror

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

use self::private::{Because, Message as IsMessage};

/// Attach a message to something that failed, turning it into an error.
///
/// This is implemented for:
///
/// * [`Result<T, E>`], where the error becomes the source. This requires that
///   the [`Source`] enum has a variant for `E`.
/// * [`Option<T>`], where [`None`] becomes an error without a source.
///
/// The type of the error is the one that the message belongs to, which is
/// determined by the [`Error`] derive.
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
    M: IsMessage,
{
    /// Attach a message to something that failed, turning it into an error.
    ///
    /// The message is built even if nothing failed. Use
    /// [`with_context`][Context::with_context] if that is expensive.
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

    /// Like [`context`][Context::context], but the message is only built if
    /// something failed.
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
    M: Because<E, R> + IsMessage<Error = R>,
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
    M: IsMessage,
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
