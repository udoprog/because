# Why because?

Most Rust crates reach for one of two error styles: an enum with `thiserror`, or
a type-erased `anyhow::Error`. Both are great at what they do, and `because`
sits in the space between them.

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
* **Use [`anyhow`]** in applications where you want ad-hoc context strings and
  don't want to declare an error type at all.
* **Use `because`** when you want a concrete, typed `Error` struct (including in
  libraries or `no_std`), many operations fail for the same few underlying
  reasons, and you want to keep message and source details private while still
  getting crisp call-site context.

[`thiserror`]: https://docs.rs/thiserror
[`anyhow`]: https://docs.rs/anyhow
