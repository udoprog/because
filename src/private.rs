//! Implementation details of the derives. Not public API.

use core::error::Error;
use core::fmt::{self, Write};
use core::marker::PhantomData;
use core::ops::Deref;

#[cfg(feature = "alloc")]
use alloc::boxed::Box;
#[cfg(feature = "std")]
use std::{
    borrow::Cow,
    path::{self, Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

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

/// Rejects a message in a box, for a field without `#[error(boxed)]`.
///
/// `Check::<T>::new().__check()` relies on how methods are looked up, with
/// [`Unboxed`] in scope. The method for a box comes first, and has a bound which is
/// never met. That's on the method, since it would otherwise be skipped. Anything
/// else leads to the one of the trait.
///
/// This doesn't use `Deref` like [`Field`] does, since the compiler would suggest
/// calling the other method instead.
pub struct Check<T>(PhantomData<T>);

impl<T> Check<T> {
    #[inline]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

#[cfg(feature = "alloc")]
impl<T> Check<Box<T>>
where
    T: ?Sized,
{
    #[inline]
    pub fn __check(&self)
    where
        Box<T>: Marked,
    {
    }
}

/// A message which isn't in a box.
pub trait Unboxed {
    #[inline]
    fn __check(&self) {}
}

impl<T> Unboxed for Check<T> {}

/// Never implemented, see [`Check`].
#[cfg(feature = "alloc")]
#[diagnostic::on_unimplemented(
    message = "a message in a box has to be marked with `#[error(boxed)]`",
    label = "add `#[error(boxed)]` to this field",
    note = "the error is then made from the message itself, as in `.context(message)`",
    note = "a trait object can't be taken out of its box, so it has to be a field of the message instead"
)]
pub trait Marked {}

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
///
/// `K` tells apart the ways a cause can be one, and is inferred where it's used.
/// One trait for both would have impls which may overlap, since `Box<dyn Error>`
/// could implement `Error` in the future.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an error",
    label = "doesn't implement `Error`",
    note = "use `#[source(deref)]` on the variant if it dereferences to a `dyn Error`, or `#[source(debug)]` or `#[source(display)]` to report it using `Debug` or `Display` instead"
)]
pub trait AsError<K> {
    fn as_error(&self) -> &(dyn Error + 'static);
}

/// A cause which implements `Error`.
pub enum IsError {}

/// A boxed `dyn Error`. `Box<T>` only implements `Error` for sized `T`.
#[cfg(feature = "alloc")]
pub enum BoxedError {}

#[diagnostic::do_not_recommend]
impl<T> AsError<IsError> for T
where
    T: Error + 'static,
{
    #[inline]
    fn as_error(&self) -> &(dyn Error + 'static) {
        self
    }
}

#[cfg(feature = "alloc")]
macro_rules! boxed {
    ($($ty:ty),* $(,)?) => {
        $(
            #[diagnostic::do_not_recommend]
            impl AsError<BoxedError> for Box<$ty> {
                #[inline]
                fn as_error(&self) -> &(dyn Error + 'static) {
                    &**self
                }
            }
        )*
    };
}

#[cfg(feature = "alloc")]
boxed!(dyn Error, dyn Error + Send, dyn Error + Send + Sync);

/// A cause with `#[source(deref)]`, which dereferences to a `dyn Error`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't dereference to a `dyn Error`",
    label = "doesn't dereference to a `dyn Error`",
    note = "with `#[source(deref)]`, the type has to implement `Deref` to `dyn Error`, `dyn Error + Send` or `dyn Error + Send + Sync`"
)]
pub trait DerefError {
    fn as_error(&self) -> &(dyn Error + 'static);
}

#[diagnostic::do_not_recommend]
impl<T> DerefError for T
where
    T: Deref,
    T::Target: DynError,
{
    #[inline]
    fn as_error(&self) -> &(dyn Error + 'static) {
        self.deref().as_dyn_error()
    }
}

/// A `dyn Error`, which can be upcast to one without auto traits.
pub trait DynError {
    fn as_dyn_error(&self) -> &(dyn Error + 'static);
}

macro_rules! dyn_error {
    ($($ty:ty),* $(,)?) => {
        $(
            impl DynError for $ty {
                #[inline]
                fn as_dyn_error(&self) -> &(dyn Error + 'static) {
                    self
                }
            }
        )*
    };
}

dyn_error!(dyn Error, dyn Error + Send, dyn Error + Send + Sync);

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

/// The causes of an error, from its source onwards.
fn causes(error: &dyn Error) -> impl Iterator<Item = &(dyn Error + 'static)> {
    core::iter::successors(error.source(), |cause| (*cause).source())
}

/// Displays an error followed by its causes, for `{:#}`.
///
/// Everything is formatted with `{}`: an error which shows its own causes for
/// `{:#}` would otherwise repeat them.
pub fn chain(error: &dyn Error, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{error}")?;

    for cause in causes(error) {
        write!(f, ": {cause}")?;
    }

    Ok(())
}

/// Reports an error and its causes, for `{:?}`, laid out like `anyhow` does.
///
/// The message comes first, as it is displayed. If there are causes, it's followed
/// by a blank line, `Caused by:`, and every cause on a line of its own, indented by
/// four spaces. With more than one cause, they are numbered from zero, right
/// aligned in five columns. Further lines of a cause are indented to line up with
/// its first one.
pub fn report(error: &dyn Error, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{error}")?;

    let Some(first) = error.source() else {
        return Ok(());
    };

    f.write_str("\n\nCaused by:")?;
    let numbered = first.source().is_some();

    for (n, cause) in causes(error).enumerate() {
        f.write_char('\n')?;

        let mut indented = Indented {
            inner: f,
            number: numbered.then_some(n),
            started: false,
        };

        write!(indented, "{cause}")?;
    }

    Ok(())
}

/// Indents every line written to it, numbering the first one if asked to.
struct Indented<'a, 'b> {
    inner: &'a mut fmt::Formatter<'b>,
    number: Option<usize>,
    started: bool,
}

impl fmt::Write for Indented<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for (i, line) in s.split('\n').enumerate() {
            if !self.started {
                self.started = true;

                match self.number {
                    Some(number) => write!(self.inner, "{number: >5}: ")?,
                    None => self.inner.write_str("    ")?,
                }
            } else if i > 0 {
                self.inner.write_char('\n')?;

                match self.number {
                    Some(_) => self.inner.write_str("       ")?,
                    None => self.inner.write_str("    ")?,
                }
            }

            self.inner.write_str(line)?;
        }

        Ok(())
    }
}

/// A field which is displayed by a message.
///
/// `*Field::new(field).__as_display()` is the field itself, unless it's a path.
/// Then it's a [`DisplayPath`], since paths don't implement `Display`.
///
/// This relies on how methods are looked up: the one for paths comes first, but
/// is skipped if its bounds aren't met, and then `Deref` leads to the one of
/// [`Plain`]. The field's own methods are never considered. The name of the method
/// is unusual because a trait in scope can have one for every type.
pub struct Field<'a, T>(Plain<'a, T>)
where
    T: ?Sized;

impl<'a, T> Field<'a, T>
where
    T: ?Sized,
{
    #[inline]
    pub fn new(value: &'a T) -> Self {
        Self(Plain(value))
    }
}

#[cfg(feature = "std")]
impl<'a, T> Field<'a, T>
where
    T: ?Sized + AsPath,
{
    #[inline]
    pub fn __as_display(&self) -> DisplayPath<'a, T> {
        DisplayPath(self.0.0)
    }
}

impl<'a, T> Deref for Field<'a, T>
where
    T: ?Sized,
{
    type Target = Plain<'a, T>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// A field which isn't a path.
pub struct Plain<'a, T>(&'a T)
where
    T: ?Sized;

impl<'a, T> Plain<'a, T>
where
    T: ?Sized,
{
    #[inline]
    pub fn __as_display(&self) -> &'a T {
        self.0
    }
}

/// A path, or something that points to one.
#[cfg(feature = "std")]
pub trait AsPath {
    fn as_path(&self) -> &Path;
}

#[cfg(feature = "std")]
impl AsPath for Path {
    #[inline]
    fn as_path(&self) -> &Path {
        self
    }
}

#[cfg(feature = "std")]
impl AsPath for PathBuf {
    #[inline]
    fn as_path(&self) -> &Path {
        self
    }
}

#[cfg(feature = "std")]
impl AsPath for Cow<'_, Path> {
    #[inline]
    fn as_path(&self) -> &Path {
        self
    }
}

#[cfg(feature = "std")]
macro_rules! pointer {
    ($($ty:ty),* $(,)?) => {
        $(
            impl<T> AsPath for $ty
            where
                T: ?Sized + AsPath,
            {
                #[inline]
                fn as_path(&self) -> &Path {
                    T::as_path(self)
                }
            }
        )*
    };
}

#[cfg(feature = "std")]
pointer!(&T, Box<T>, Rc<T>, Arc<T>);

/// Displays a path. Anything else is formatted like the field, which can be used
/// in several ways by the same message.
///
/// Dereferencing it does nothing, since the derive does so with any field.
#[cfg(feature = "std")]
pub struct DisplayPath<'a, T>(&'a T)
where
    T: ?Sized;

#[cfg(feature = "std")]
impl<T> Deref for DisplayPath<'_, T>
where
    T: ?Sized,
{
    type Target = Self;

    #[inline]
    fn deref(&self) -> &Self {
        self
    }
}

#[cfg(feature = "std")]
impl<T> fmt::Display for DisplayPath<'_, T>
where
    T: ?Sized + AsPath,
{
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        path::Display::fmt(&self.0.as_path().display(), f)
    }
}

#[cfg(feature = "std")]
impl<T> fmt::Debug for DisplayPath<'_, T>
where
    T: ?Sized + fmt::Debug,
{
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, f)
    }
}

#[cfg(feature = "std")]
impl<T> fmt::Pointer for DisplayPath<'_, T>
where
    T: ?Sized + fmt::Pointer,
{
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(self.0, f)
    }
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
