# Writing messages

`#[derive(because::Message)]` implements `Display` for an enum or struct. Each
variant (or the struct itself) carries a `#[message("...")]` attribute with a
format string like `format!`.

```rust
#[derive(because::Message)]
enum Message {
    #[message("Missing header")]
    MissingHeader,
    #[message("Missing key {0:?} in section {1}")]
    MissingKey(&'static str, u32),
    #[message("Missing byte at {offset:#x}")]
    MissingByte { offset: usize },
}
```

A struct works the same way when you only need a single message:

```rust
#[derive(because::Message)]
#[message("Missing user {id}")]
struct MissingUser {
    id: u32,
}
```

## Best practices

A good `Message` gives callers context about **what the library was doing** when
the error occurred, and leaves **why it failed** to `Source`.

* **Describe the operation, not the cause.** When wrapping a source error, write
  what your code was trying to do (`"Reading {path}"`, `"Parsing port {0:?}"`,
  `"Connecting to {host}"`) rather than restating the underlying error (`"I/O
  error"`, `"Invalid number"`). The `source` already reports what went wrong
  underneath, so the chain reads cleanly without duplicating information:

  ```text
  Starting server
    caused by: Reading config.toml
    caused by: No such file or directory
  ```

* **Include the details the source doesn't know.** Standard errors rarely carry
  the inputs that triggered them—`io::Error` doesn't include the file path, and
  `ParseIntError` doesn't say which setting or input failed to parse. Capturing
  those values in your message turns a generic cause into an actionable error.
* **Keep wording concise so chains stack cleanly.** Short present-participle
  phrases (`"Starting server"`, `"Reading {path}"`, `"Decoding header"`) compose
  well when errors reference themselves across layers, without stacking
  repetitive `"Failed to ..."` prefixes at every step.
* **State the condition directly when there is no source.** A message used on an
  `Option` or with `Error::from(message)` has no underlying cause, so it is all
  that gets reported. Say what was wrong (`"Expected {expected} bytes, got
  {actual}"`), and for an `Option`, what is missing:

  ```rust
  port.context(Message::MissingPort)?; // "Missing port"
  port.context(Message::ParsingPort)?; // "Parsing port", but what went wrong?
  ```

  To keep the action phrase, give the reason with `ok_or`. This needs a variant
  in `Source` which holds a `&'static str` and is marked
  [`#[source(display)]`](sources.md#types-that-dont-implement-error):

  ```rust
  // With {:#}: "Parsing port: no value"
  port.ok_or("no value").context(Message::ParsingPort)?;
  ```

* **Keep the happy path cheap.** Prefer copyable fields or `&'static str` when
  practical; if constructing a message clones or allocates (such as `PathBuf` or
  `String`), attach it with `.with_context(|| ...)` so the work only happens on
  failure.

## Referencing fields

Format strings refer directly to the fields of the variant or struct:

* `{name}` formats the named field `name`.
* `{0}`, `{1}`, ... format unnamed fields by position.
* `{}` formats the next unnamed field, starting at `0`.

All standard [`std::fmt`] specifiers work, including debug (`{0:?}`),
alternate hex (`{offset:#x}`), and dynamic width or precision taken from another
field:

```rust
#[derive(because::Message)]
enum Message {
    #[message("Copying {} to {}")]
    Copying(&'static str, &'static str),
    #[message("Replacing {1} with {0}")]
    Replacing(&'static str, &'static str),
    #[message("Padding {0:0>1$}")]
    Padding(u32, usize),
}
```

Fields that aren't referenced in the format string are ignored, and don't need
to implement `Display` or `Debug`.

## Paths in messages

In Rust's standard library, `Path` and `PathBuf` do not implement `Display`, so
formatting them normally requires calling `.display()`.

With the `std` feature enabled (the default), `because::Message` handles path
fields automatically. This works for `Path`, `PathBuf`, `Cow<'_, Path>`, and
references or smart pointers (`&T`, `Box<T>`, `Rc<T>`, `Arc<T>`) to any of them:

```rust
use std::path::{Path, PathBuf};

#[derive(because::Message)]
enum Message {
    #[message("Reading {0}")]
    Reading(PathBuf),
    #[message("Writing {path}")]
    Writing { path: &'static Path },
}
```

Debug formatting (`{path:?}`) still uses the path's `Debug` implementation.

## Extra format arguments

When you need to compute a value or format an expression, pass arguments after
the format string. Inside those expressions, refer to fields with `.name` or
`.0`:

```rust
const MAX: usize = 4;

#[derive(because::Message)]
enum Message {
    #[message("Sending {} bytes", .0.len())]
    Sending(Vec<u8>),
    #[message("Sending {len} bytes to {0}", len = .1.len())]
    SendingTo(&'static str, Vec<u8>),
    #[message("Expected at most {max} bytes, got {}", .actual, max = MAX)]
    TooLong { actual: usize },
    #[message("Creating {name}", name = .0.with_extension("txt").display())]
    Creating(PathBuf),
}
```

A few rules to keep in mind:

* A named argument like `len = .1.len()` is referenced as `{len}` and shadows a
  field with the same name.
* Positional arguments are consumed by `{}`. Once you pass positional arguments,
  `{}` refers to those arguments rather than the fields. If the variant has
  unnamed fields, `{0}` is disallowed alongside positional arguments so there is
  no ambiguity.
* Automatic path display applies to direct field placeholders; inside an
  expression argument, call `.display()` as usual.

## Constraints

* Generic parameters and `where` clauses are not supported.
* Every variant of an enum (or the struct itself) must have a `#[message(...)]`
  attribute.
* Every placeholder in the format string must refer to a real field or argument;
  unknown placeholders fail to compile.

[`std::fmt`]: https://doc.rust-lang.org/std/fmt/index.html
