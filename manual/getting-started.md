# Getting started

Add `because` to your crate:

```sh
cargo add because
```

Or in `Cargo.toml`:

```toml
[dependencies]
because = "0.1"
```

## Your first error

An error in `because` is made of three small types, usually tucked away in an
`error` module:

* `Error` is the type your functions return. It holds a `message` and an
  optional `source`.
* `Message` lists what your code was trying to do.
* `Source` lists the underlying errors that can cause a failure.

```rust
use because::Context;

mod error {
    use std::io;
    use std::num::ParseIntError;

    #[derive(because::Error)]
    pub struct Error {
        message: Message,
        source: Option<Box<Source>>,
    }

    #[derive(because::Message)]
    pub(crate) enum Message {
        #[message("Reading {path}")]
        Reading { path: &'static str },
        #[message("Missing port")]
        MissingPort,
        #[message("Parsing port {0:?}")]
        ParsingPort(String),
    }

    #[derive(Debug, because::Source)]
    enum Source {
        Io(io::Error),
        ParseInt(ParseIntError),
    }
}

use error::{Error, Message};
```

Notice the visibility: `Error` is `pub`, `Message` is `pub(crate)`, and `Source`
is private to the `error` module. Callers see a single `Error` type, while your
crate stays free to add, rename or remove messages and sources without breaking
its public API.

## Attaching context

Import [`because::Context`] and call `.context(...)` on any `Result` or
`Option`:

```rust
fn read_port(path: &'static str) -> Result<u16, Error> {
    let config = std::fs::read_to_string(path).context(Message::Reading { path })?;
    parse_port(&config)
}

fn parse_port(config: &str) -> Result<u16, Error> {
    let port = config.strip_prefix("port=").context(Message::MissingPort)?;
    port.parse().context(Message::ParsingPort(port.to_owned()))
}
```

Three things happen here:

1. `std::fs::read_to_string(path)` returns `Result<String, io::Error>`.
   Because `Source` has an `Io(io::Error)` variant, `.context(Message::Reading { path })`
   wraps the `io::Error` in `Source::Io`, boxes it, and pairs it with the
   message.
2. `config.strip_prefix("port=")` returns `Option<&str>`. When it is `None`,
   `.context(Message::MissingPort)` builds an `Error` with `source: None`.
3. `port.parse()` returns `Result<u16, ParseIntError>`. That matches
   `Source::ParseInt`, so `.context(...)` pairs it with `Message::ParsingPort`.

If `read_port` fails on a missing file:

* `error.to_string()` is `"Reading config.toml"`.
* `std::error::Error::source(&error)` is the original `io::Error`.

## Avoiding work on the happy path

`.context(message)` evaluates `message` before checking whether the operation
succeeded. When building the message allocates (like cloning a `String` or
`PathBuf`), use `.with_context(|| ...)` instead so the closure only runs on
`Err` or `None`:

```rust
fn parse_port(config: &str) -> Result<u16, Error> {
    let port = config.strip_prefix("port=").context(Message::MissingPort)?;
    port.parse()
        .with_context(|| Message::ParsingPort(port.to_owned()))
}
```

## Constructing an error directly

You don't need a failing `Result` or `Option` to produce an `Error`. Every
`Error` implements `From<Message>`, so you can convert a message directly or let
`?` do it for you:

```rust
fn check_port(port: u16) -> Result<u16, Error> {
    if port == 0 {
        return Err(Error::from(Message::MissingPort));
    }

    Ok(port)
}
```

## Walking the error chain

`because::Error` implements `core::error::Error`, `Display` and `Debug`. It
works with standard error reporting, `?`, `anyhow`, `miette`, or a plain loop
over `.source()`:

```rust
use std::error::Error as _;

fn print_error(error: &dyn std::error::Error) {
    eprintln!("error: {error}");

    let mut source = error.source();
    while let Some(cause) = source {
        eprintln!("  caused by: {cause}");
        source = cause.source();
    }
}
```

[`because::Context`]: https://docs.rs/because/latest/because/trait.Context.html
