# Declaring sources

`#[derive(because::Source)]` is used on an enum where each variant wraps a
single unnamed field:

```rust
use std::io;
use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug, because::Source)]
enum Source {
    Io(io::Error),
    ParseInt(ParseIntError),
    ParseFloat(ParseFloatError),
}
```

For each variant, the derive implements `From<T> for Source`, which is what
allows `.context(...)` to accept a `Result<_, T>` and store `T` in your error.

## Inspecting and downcasting

`Error::source()` returns `Option<&(dyn core::error::Error + 'static)>` pointing
directly to the inner value, so callers can format it or downcast it to its
original type:

```rust
use std::error::Error as _;
use std::num::{IntErrorKind, ParseIntError};

let source = error.source().unwrap();
let parse_err = source.downcast_ref::<ParseIntError>().unwrap();
assert_eq!(parse_err.kind(), &IntErrorKind::PosOverflow);
```

## Boxed errors

A cause supplied from elsewhere, such as by a caller of your library, is often
a `Box<dyn Error>`. It can be a variant as it is, also with `+ Send` or
`+ Send + Sync`:

```rust
#[derive(Debug, because::Source)]
enum Source {
    Other(Box<dyn std::error::Error + Send + Sync>),
}
```

`Error::source()` returns the boxed error itself, so it can be downcast to its
original type, and its own causes are part of the chain.

## Types that don't implement `Error`

Sometimes a library fails with a type that only implements `Debug` or `Display`
(for example, an error code, a `String`, or a `JsValue`).

Mark the variant with `#[source(debug)]` or `#[source(display)]` to report it
through that trait instead:

```rust
#[derive(Debug)]
struct Code(u32);

#[derive(Debug, because::Source)]
enum Source {
    #[source(debug)]
    Code(Code),
    #[source(display)]
    Text(String),
}
```

When `error.source()` is called, `because` wraps the reference in a transparent
adapter implementing `core::error::Error`, so `source.to_string()` prints
`"Code(42)"` or the `String` contents without allocating.

## Types that dereference to an error

Some error types, such as `anyhow::Error` and `eyre::Report`, don't implement
`Error` themselves, but dereference to a `dyn Error`. With `#[source(display)]`
only their outermost message would be reported. Mark the variant with
`#[source(deref)]` instead:

```rust
#[derive(Debug, because::Source)]
enum Source {
    #[source(deref)]
    Other(anyhow::Error),
}
```

`Error::source()` returns the error it dereferences to, so it can be downcast,
and its causes are part of the chain shown by `{:#}`. The type has to implement
`Deref` with a `Target` of `dyn Error`, `dyn Error + Send` or
`dyn Error + Send + Sync`.

## Multiple variants of the same type

If two variants wrap the same type, implementing `From` for both would conflict.
Add `no_from` to the variant you want to construct explicitly:

```rust
#[derive(Debug, because::Source)]
enum Source {
    #[source(display)]
    Syntax(String),
    #[source(display, no_from)]
    Runtime(String),
}
```

`Err(String::from("..."))` converts into `Source::Syntax` via `.context(...)`.
To pick `Source::Runtime`, map it explicitly first:

```rust
let error = result.map_err(Source::Runtime).context(Message::Running)?;
```

`no_from` can be combined with `debug`, `display` or `deref` in one attribute
(`#[source(display, no_from)]`) or across two attributes.

## Nested errors

An error can reference itself as a source, letting you build a multi-layer chain
of `because` errors as you move up the call stack—similar to `anyhow`, but
statically typed. Because the type is recursive, box the source field in
`Error`:

```rust
#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(Debug, because::Source)]
enum Source {
    Io(std::io::Error),
    Nested(Error),
}
```

Now a higher-level function can attach its own message to a lower-level
`Result<T, Error>`:

```rust
fn load_app(path: &Path) -> Result<App, Error> {
    let port = read_port(path).context(Message::LoadingApp)?;
    Ok(App { port })
}
```

Walking `.source()` yields `"Loading app"` → `"Reading config.toml"` →
`"No such file or directory"`. Formatting the error with `{:#}` prints all of
them, like `anyhow` does, while `{}` only prints the message:

```rust
println!("{error}");
// Loading app

println!("{error:#}");
// Loading app: Reading config.toml: No such file or directory (os error 2)
```

## Constraints

* Must be an enum whose variants each have a single unnamed field.
* Generic parameters and `where` clauses are not supported.
* Source types must be `'static`.
