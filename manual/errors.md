# The Error struct

`#[derive(because::Error)]` turns a struct with named fields into your error
type. An enum, or a struct with a message of its own, is an error without a
source, which is described [below](#errors-with-a-message-of-their-own).

```rust
#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}
```

## What the derive implements

For your struct, `#[derive(because::Error)]` generates:

* `core::fmt::Display` — delegates to the `message` field. With `{:#}`, every cause
  follows the message, separated by `: `.
* `core::fmt::Debug` — `{:?}` reports the error like `anyhow` does: the message
  as written, then, if there is a source, a blank line, `Caused by:` and every
  cause on a line of its own, numbered when there is more than one. This is what
  `.unwrap()`, `.expect()` and returning an error from `main` print. `{:#?}`
  formats the struct instead, using the message's `Display` output (quoted as a
  string) along with any other fields, so `Message` does not even need to derive
  `Debug`.
* `core::error::Error` — returns the underlying cause from `source()`, if one is
  present.
* `From<Message>` — constructs an error with no source.
* Wiring for [`because::Context`], so `.context(message)` and
  `.with_context(|| message)` produce your `Error`.

Because the message type decides which `Error` is constructed by `.context()`, a
given `Message` type can only belong to one `Error` struct.

## Storing the source

The `source` field can be written in three ways:

1. **Boxed** (`source: Option<Box<Source>>`) — keeps `Error` small on the stack,
   which is usually what you want for `Result<T, Error>`. Requires the `alloc`
   feature (enabled by default through `std`).
2. **Inline** (`source: Option<Source>`) — avoids heap allocation. Works in bare
   `no_std` environments without an allocator.
3. **Omitted** — for errors that never wrap another error:

```rust
#[derive(because::Error)]
struct Error {
    message: Message,
}

#[derive(because::Message)]
enum Message {
    #[message("Expected {expected} bytes, got {actual}")]
    BadLength { expected: usize, actual: usize },
}

fn check(bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() != 4 {
        return Err(Message::BadLength {
            expected: 4,
            actual: bytes.len(),
        }.into());
    }

    Ok(())
}
```

Even without a `source` field, you can still use `.context(message)` on an
`Option<T>` or convert a `Message` with `From` / `?`. The message is then all
that gets reported, so it should
[say what is wrong or missing](messages.md#best-practices).

## Boxing the message

An `Error` is at least as large as the largest variant of its `Message`, so a
single variant with a few `String` fields makes every `Result<T, Error>` large.
Clippy reports this as [`result_large_err`] once the error reaches 128 bytes.

Mark the field with `#[error(boxed)]` to store the message in a box instead:

```rust
#[derive(because::Error)]
struct Error {
    #[error(boxed)]
    message: Box<Message>,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
enum Message {
    #[message("Missing {0}")]
    Missing(&'static str),
    #[message("Copying {from} to {to} as {user}")]
    Copying { from: String, to: String, user: String },
}

#[derive(Debug, because::Source)]
enum Source {
    Io(std::io::Error),
}

fn port(port: Option<u16>) -> Result<u16, Error> {
    port.context(Message::Missing("port"))
}
```

The box is only how the message is stored. `.context(message)`,
`.with_context(|| message)` and `Error::from(message)` all take the message
itself. It's only put in a box once there is an error.

This is worth it when a message is large and can't easily be made smaller. If the
message is small, the box only costs an allocation for every error.

The type has to be written out as `Box<Message>`, since this is where the derive
finds the message: an alias such as `type Boxed = Box<Message>` is an error. So is
a box without `#[error(boxed)]`.

## Custom field names and extra fields

By default, the derive looks for fields named `message` and `source`. If you
prefer other names, mark them with `#[message]` and `#[source]`.

Any additional fields on the struct are initialized with `Default::default()`
when an error is created:

```rust
use std::str::Utf8Error;
use because::Context;

#[derive(because::Error)]
struct Error {
    #[message]
    operation: Operation,
    #[source]
    cause: Option<Cause>,
    retries: u32,
}

#[derive(because::Message)]
#[message("Decoding name")]
struct Operation;

#[derive(Debug, because::Source)]
enum Cause {
    Utf8(Utf8Error),
}

let mut error = std::str::from_utf8(b"\xff").context(Operation).unwrap_err();
assert_eq!(error.retries, 0);
error.retries += 1;
```

## Your own methods and conversions

Because `Error` is a regular struct you declare, you can add inherent methods,
constructors, or extra `From` implementations to it:

```rust
impl Error {
    pub fn is_not_found(&self) -> bool {
        matches!(
            self.source.as_deref(),
            Some(Source::Io(err)) if err.kind() == std::io::ErrorKind::NotFound
        )
    }
}
```

This lets you expose targeted inspection methods to callers without making
`Message` or `Source` public.

## Errors with a message of their own

Some errors have nothing underneath them, and callers `match` on them, such as
the reasons a request is invalid. Derive `Error` on an enum with
`#[message("...")]` on every variant, or on a struct with one on itself:

```rust
#[derive(PartialEq, because::Error)]
pub enum Invalid {
    #[message("Must be at least {min} characters")]
    TooShort { min: usize },
    #[message("An email is required")]
    EmailRequired,
}

#[derive(because::Error)]
#[message("Timed out after {seconds}s")]
pub struct TimedOut {
    seconds: u64,
}

fn validate(password: &str) -> Result<(), Invalid> {
    if password.len() < 8 {
        return Err(Invalid::TooShort { min: 8 });
    }

    Ok(())
}
```

The messages are written as in [a message](messages.md), where `thiserror` has
`#[error("...")]`. Such an error is its own message, and has no source:

* `core::fmt::Display` — the message. `{:#}` is the same, since there are no
  causes.
* `core::fmt::Debug` — `{:?}` is the message too, as in a report without causes,
  and `{:#?}` shows the variant and its fields like a derived `Debug` would. Don't
  derive `Debug` as well.
* `core::error::Error` — `source()` always returns `None`.

It can be [the source of another error](sources.md), so a variant such as
`Invalid(Invalid)` in your `Source` wraps it like any other cause. It isn't a
message, though, so it can't be given to `.context(...)`.

Since there is no source, `#[source]` and fields called `source` are errors. A
struct with a message of its own can't have a field called `message` either.

## Constraints

* The struct must have named fields, unless it has a message of its own.
* Generic parameters and `where` clauses are not supported.
* Field default values are not supported.
* `#[message]` and `#[source]` take no arguments and can each be used on at most
  one field.
* `#[error(boxed)]` can only be used on the message. It doesn't say which field
  that is, so one that isn't called `message` needs `#[message]` too.

[`because::Context`]: https://docs.rs/because/latest/because/trait.Context.html
[`result_large_err`]: https://rust-lang.github.io/rust-clippy/stable/index.html#result_large_err
