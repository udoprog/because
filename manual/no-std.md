# Features and `no_std`

`because` is `#![no_std]` by default and has two Cargo features:

* **`std`** (enabled by default) — automatically formats `Path`, `PathBuf`,
  `Cow<'_, Path>`, and smart pointers to them in `#[derive(because::Message)]`.
  Enables `alloc`.
* **`alloc`** — enables storing the source as `Option<Box<Source>>` to keep
  the size of `Error` small on the stack, and `Box<dyn Error>` variants in a
  source.

## With `alloc`, without `std`

```toml
[dependencies]
because = { version = "0.2", default-features = false, features = ["alloc"] }
```

You get `Option<Box<Source>>`, `core::error::Error`, and everything else in the
crate except automatic `Path` display.

## Without an allocator

```toml
[dependencies]
because = { version = "0.2", default-features = false }
```

Store the source inline as `Option<Source>` (or omit the `source` field
entirely):

```rust
#![no_std]

use core::str::Utf8Error;
use because::Context;

#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Source>,
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("Decoding header")]
    DecodingHeader,
}

#[derive(Debug, because::Source)]
enum Source {
    Utf8(Utf8Error),
}
```

## Minimum supported Rust version

`because` requires Rust **1.85** or newer (edition 2024, `core::error::Error`).
