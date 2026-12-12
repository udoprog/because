# Why because?

Most Rust crates reach for one of two error styles: an enum with `thiserror`, or
a dynamic `anyhow::Error` container. Both are great at what they do, and
`because` sits in the space between them.

## Static error chains, like `anyhow` for libraries

In an application, [`anyhow`] is the right choice: it is a dynamic container for
any error chain, letting you layer `.context(...)` messages over whatever fails
as an error unwinds up the call stack.

Libraries usually cannot return `anyhow::Error`—callers expect a concrete, typed
error they can inspect, compose, or use in `no_std`. `because` mimics `anyhow`'s
pattern statically so that it is suitable for libraries. Instead of a dynamic
container, your crate declares its error chain up front with two decoupled
types: a `Message` for the context attached at each step, and a `Source` for the
underlying causes. Because the two are separate, `.context(...)` works much like
`anyhow`'s—pairing any declared message with any declared cause right where a
call fails—while keeping everything concrete, inspectable, and private behind
your `Error` struct.

## Building chains across layers

Like `anyhow`, a `because` error is not limited to a single message and cause.
An error can reference itself as a variant in `Source` (with a boxed `source`
field), letting higher-level functions attach their own typed context to a
lower-level `Result<T, Error>`:

```rust
use std::path::{Path, PathBuf};

#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("Starting server")]
    StartingServer,
    #[message("Reading {0}")]
    Reading(PathBuf),
}

#[derive(Debug, because::Source)]
enum Source {
    Io(io::Error),
    Nested(Error),
}

fn read_config(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).with_context(|| Message::Reading(path.to_owned()))
}

fn start_server() -> Result<(), Error> {
    let _config = read_config(Path::new("config.toml")).context(Message::StartingServer)?;
    Ok(())
}
```

Walking `.source()` yields `"Starting server"` → `"Reading config.toml"` →
`"No such file or directory"`—a multi-layer causal chain built entirely out of
your crate's own static error type.

## The problem with coupling message and cause

Suppose a program works with files. It opens a config file, reads a lock file,
writes a cache file, and renames a temporary file. All four can fail with
`io::Error`, and you want each error to say which file and which step failed.

With a single enum, every variant has to carry the `io::Error` itself:

```rust
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Reading config {path}")]
    ReadConfig { path: PathBuf, source: io::Error },
    #[error("Reading lock {path}")]
    ReadLock { path: PathBuf, source: io::Error },
    #[error("Writing cache {path}")]
    WriteCache { path: PathBuf, source: io::Error },
    #[error("Renaming {from} to {to}")]
    Rename { from: PathBuf, to: PathBuf, source: io::Error },
}
```

Every call site has to map the error by hand:

```rust
std::fs::read_to_string(&path)
    .map_err(|source| Error::ReadConfig { path: path.clone(), source })?;
```

And if a step can fail with either `io::Error` or `toml::de::Error`, you end up
splitting it into two variants or adding an intermediate error type.

## Separating what failed from why

In `because`, `Message` only describes what you were doing, and `Source` only
lists what can go wrong underneath:

```rust
#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("Reading config {0}")]
    ReadConfig(PathBuf),
    #[message("Reading lock {0}")]
    ReadLock(PathBuf),
    #[message("Writing cache {0}")]
    WriteCache(PathBuf),
    #[message("Renaming {from} to {to}")]
    Rename { from: PathBuf, to: PathBuf },
}

#[derive(Debug, because::Source)]
enum Source {
    Io(io::Error),
    Toml(toml::de::Error),
}
```

At the call site:

```rust
let text = std::fs::read_to_string(&path)
    .with_context(|| Message::ReadConfig(path.clone()))?;
let config: Config = toml::from_str(&text)
    .with_context(|| Message::ReadConfig(path.clone()))?;
```

Notice that `Message::ReadConfig` didn't have to mention `io::Error` or
`toml::de::Error`, and `PathBuf` formatted without `.display()`. If you add a
new operation later, you add one variant to `Message`. If you add a new
dependency with its own error type, you add one variant to `Source`.

## Choosing the right tool

* **Use [`thiserror`]** when callers need to `match` on specific failure
  variants, and each variant has its own distinct cause.
* **Use [`anyhow`]** in applications, where a dynamic container for any error
  chain and ad-hoc context strings are the right choice.
* **Use `because`** when you want `anyhow`-style `.context(...)` and multi-layer
  error chains declared statically in a library (or `no_std`), with a concrete
  `Error` struct that keeps message and source details private.

[`thiserror`]: https://docs.rs/thiserror
[`anyhow`]: https://docs.rs/anyhow
