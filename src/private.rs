//! Implementation details of the derives. Not public API.

use core::error::Error;
use core::fmt::{self, Write};

#[cfg(feature = "alloc")]
use alloc::boxed::Box;

/// A message and the error it belongs to. Implemented by `derive(Error)`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not the message of an error",
    label = "not the message of an error",
    note = "a message has to be used in a struct with `#[derive(because::Error)]`"
)]
pub trait Message: Sized {
    type Error;

    fn into_error(self) -> Self::Error;
}

/// A message which can be caused by `E`, which makes it the error `T`.
/// Implemented by `derive(Error)`.
///
/// `T` is a parameter so that using a message in two errors only conflicts once,
/// in [`Message`].
#[diagnostic::on_unimplemented(
    message = "`{E}` can't be the source of `{Self}`",
    label = "can't have a source",
    note = "the message has to belong to an error with a `source` field"
)]
pub trait Because<E, T>: Message {
    fn because(self, cause: E) -> T;
}

/// An enum of sources. Implemented by `derive(Source)`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a source",
    label = "not a source",
    note = "a source has to be an enum with `#[derive(because::Source)]`"
)]
pub trait Source: Sized + 'static {
    fn as_error(&self) -> &(dyn Error + 'static);
}

/// The type of the field holding the source.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be used to store the source of an error",
    label = "can't store a source",
    note = "the field has to be `Option<Source>` or `Option<Box<Source>>`, where `Source` is an enum with `#[derive(because::Source)]`"
)]
pub trait Slot {
    fn empty() -> Self;

    fn source(&self) -> Option<&(dyn Error + 'static)>;
}

impl<S> Slot for Option<S>
where
    S: Store,
{
    #[inline]
    fn empty() -> Self {
        None
    }

    #[inline]
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.as_ref()?.load().as_error())
    }
}

/// A slot which can be filled with a source made from `E`.
///
/// Bounds on this don't name the source, since a projection in the bounds of an
/// implementation is reported at the derive if it can't be resolved.
pub trait Fill<E> {
    fn fill(cause: E) -> Self;
}

impl<S, E> Fill<E> for Option<S>
where
    S: Store,
    S::Source: From<E>,
{
    #[inline]
    fn fill(cause: E) -> Self {
        Some(S::store(S::Source::from(cause)))
    }
}

/// Either a source, or a box containing one. Implemented for the former by
/// `derive(Source)`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a source",
    label = "not a source",
    note = "a source has to be an enum with `#[derive(because::Source)]`, or a `Box` containing one"
)]
pub trait Store {
    type Source: Source;

    fn store(source: Self::Source) -> Self;

    fn load(&self) -> &Self::Source;
}

#[cfg(feature = "alloc")]
impl<S> Store for Box<S>
where
    S: Source,
{
    type Source = S;

    #[inline]
    fn store(source: S) -> Self {
        Box::new(source)
    }

    #[inline]
    fn load(&self) -> &S {
        self
    }
}

/// A cause which is an error itself.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an error",
    label = "doesn't implement `Error`",
    note = "use `#[source(debug)]` or `#[source(display)]` on the variant to report it using `Debug` or `Display` instead"
)]
pub trait AsError {
    fn as_error(&self) -> &(dyn Error + 'static);
}

#[diagnostic::do_not_recommend]
impl<T> AsError for T
where
    T: Error + 'static,
{
    #[inline]
    fn as_error(&self) -> &(dyn Error + 'static) {
        self
    }
}

macro_rules! adapter {
    ($(#[$meta:meta])* $name:ident, $as:ident, $trait:ident) => {
        $(#[$meta])*
        #[repr(transparent)]
        struct $name<T>(T);

        impl<T> $name<T> {
            #[inline]
            fn new(value: &T) -> &Self {
                // SAFETY: The type is a transparent wrapper around `T`, so a
                // reference to one is a valid reference to the other.
                unsafe { &*(value as *const T).cast::<Self>() }
            }
        }

        impl<T> fmt::Display for $name<T>
        where
            T: fmt::$trait,
        {
            #[inline]
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::$trait::fmt(&self.0, f)
            }
        }

        impl<T> fmt::Debug for $name<T>
        where
            T: fmt::$trait,
        {
            #[inline]
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::$trait::fmt(&self.0, f)
            }
        }

        impl<T> Error for $name<T> where T: fmt::$trait {}

        #[inline]
        pub fn $as<T>(value: &T) -> &(dyn Error + 'static)
        where
            T: fmt::$trait + 'static,
        {
            $name::new(value)
        }
    };
}

adapter! {
    /// Makes an error out of something which only implements `Debug`.
    DebugError, debug, Debug
}

adapter! {
    /// Makes an error out of something which only implements `Display`.
    DisplayError, display, Display
}

/// Debug something as the string that it displays as.
pub struct Quoted<'a, T>(pub &'a T);

impl<T> fmt::Debug for Quoted<'_, T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char('"')?;
        write!(Escape(f), "{}", self.0)?;
        f.write_char('"')
    }
}

struct Escape<'a, 'b>(&'a mut fmt::Formatter<'b>);

impl fmt::Write for Escape<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            // Like the `Debug` implementation of strings, which doesn't escape
            // single quotes.
            if c == '\'' {
                self.0.write_char(c)?;
            } else {
                write!(self.0, "{}", c.escape_debug())?;
            }
        }

        Ok(())
    }
}
