# because

[<img alt="github" src="https://img.shields.io/badge/github-udoprog/because-8da0cb?style=for-the-badge&logo=github" height="20">](https://github.com/udoprog/because)
[<img alt="crates.io" src="https://img.shields.io/crates/v/because.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/because)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-because-66c2a5?style=for-the-badge&logoColor=white&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">](https://docs.rs/because)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/udoprog/because/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/udoprog/because/actions?query=branch%3Amain)
[<img alt="manual" src="https://img.shields.io/badge/manual-because-2b4c7e?style=for-the-badge&logo=mdbook&logoColor=white" height="20">](https://udoprog.github.io/because/#/manual/)

<img alt="Message and Source combining into an Error: Reading config.toml caused by No such file or directory" src="https://raw.githubusercontent.com/udoprog/because/main/site/art/hero.svg" width="520">

**Errors that know what failed, and why.**

An error has two parts: a *message* that says what you were doing, and a
*source* that says what went wrong underneath. **because** keeps them as
separate types so any message can pair with any source. You declare each
operation once, declare each kind of cause once, and attach the message right
where a call can fail.

```rust
use std::path::Path;
use because::Context;

mod error {
    use std::io;
    use std::num::ParseIntError;
    use std::path::PathBuf;

    #[derive(because::Error)]
    pub struct Error {
        message: Message,
        source: Option<Box<Source>>,
    }

    #[derive(because::Message)]
    pub(crate) enum Message {
        #[message("Reading {path}")]
        Reading { path: PathBuf },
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

fn read_port(path: &Path) -> Result<u16, Error> {
    let config = std::fs::read_to_string(path)
        .with_context(|| Message::Reading { path: path.to_owned() })?;
    parse_port(&config)
}

fn parse_port(config: &str) -> Result<u16, Error> {
    let port = config
        .trim()
        .strip_prefix("port=")
        .context(Message::MissingPort)?;
    port.parse()
        .with_context(|| Message::ParsingPort(port.to_owned()))
}
```

**[Visit the site][site]** for a tour, or **[read the manual][manual]** to see
how everything fits together.

<br>

## Try it

```sh
cargo add because
```

Or add it to `Cargo.toml`:

```toml
[dependencies]
because = "0.1"
```

Then declare your `Error`, `Message` and `Source` types, import
[`because::Context`], and attach messages with `.context(...)` or
`.with_context(|| ...)`. See [Getting started][getting-started] for a
walkthrough.

<br>

## Why you'll like having it around

* **Any message, any source.** Opening, reading and writing a file can all fail
  with the same `io::Error` without repeating a `source` field on every variant.
* **Works on `Option` too.** Calling `.context(message)` on `None` produces an
  error with no source, and `Error::from(message)` builds one directly.
* **Recursive error chains.** Include your own `Error` as a variant in `Source`
  (with a boxed `source` field) so higher-level functions can wrap lower-level
  `Result<T, Error>` calls with `.context(...)`, building multi-layer chains
  within one static error type.
* **Keep internals private.** Your `Error` struct can be `pub` while `Message`
  and `Source` stay private to your crate, so you can change them freely.
* **It is still your struct.** Add extra fields (filled with `Default`), write
  inherent methods like `is_not_found()`, or implement `From` for whatever you
  need.
* **Paths format without `.display()`.** With the default `std` feature, a
  `PathBuf` or `&Path` field in a `Message` can be written straight as `{path}`.
* **Causes don't have to implement `Error`.** Mark a variant with
  `#[source(debug)]` or `#[source(display)]` to wrap error codes, strings or
  other types without allocating.
* **`no_std`, with or without an allocator.** Use `Option<Box<Source>>` with
  `alloc` to keep errors small, or `Option<Source>` in bare `no_std`.

<br>

## When to use `because`

In applications, [`anyhow`] is the right choice: it is a dynamic container for
any error chain, letting you layer `.context(...)` messages as errors bubble up
without declaring an error type.

**because** mimics that pattern statically so it is suitable for libraries. By
decoupling `Message` from `Source`, a library declares its failure contexts and
underlying causes up front as concrete types, pairs any message with any cause
at the call site, and can reference its own `Error` inside `Source` to build
multi-layer chains—all behind a single typed `Error` without type erasure or
leaking internal variants.

In [`thiserror`], the cause lives inside each variant, so every variant that has
a source carries its own field and `#[from]` only works once per source type.
That fits well when callers `match` on each variant and every variant has its
own cause. See [Why because?][why-because] for a closer comparison.

<br>

## Features

* `std` (default) — formats `Path` and `PathBuf` fields in messages without
  calling [`Path::display`]. Enables `alloc`.
* `alloc` — allows `source: Option<Box<Source>>` to keep the error small on the
  stack.

Without default features, the crate is `#![no_std]` and requires no allocator.

[`anyhow`]: https://docs.rs/anyhow
[`because::Context`]: https://docs.rs/because/latest/because/trait.Context.html
[`Path::display`]: https://doc.rust-lang.org/std/path/struct.Path.html#method.display
[`thiserror`]: https://docs.rs/thiserror
[getting-started]: https://udoprog.github.io/because/#/manual/getting-started
[manual]: https://udoprog.github.io/because/#/manual/
[site]: https://udoprog.github.io/because/
[why-because]: https://udoprog.github.io/because/#/manual/why-because
