# The because manual

Welcome! **because** is a Rust crate for errors that carry two things: what you
were doing when something failed, and what went wrong underneath.

Instead of repeating the same cause field on every variant of an error enum, you
keep the **message** and the **source** as separate types. Any message pairs
with any source, and you attach the message at the call site where an operation
fails:

```rust
use because::Context;

fn read_port(path: &str) -> Result<u16, Error> {
    let config = std::fs::read_to_string(path)
        .with_context(|| Message::Reading(path.to_owned()))?;
    let port = config.strip_prefix("port=").context(Message::MissingPort)?;
    port.parse().context(Message::ParsingPort(port.to_owned()))
}
```

## Getting started

1. [Getting started](getting-started.md): add `because` to a crate, declare your
   first error, and attach context to `Result` and `Option`.
2. [Why because?](why-because.md): how separating messages from sources changes
   error handling, and when to reach for `because`, `thiserror` or `anyhow`.

## Reference

3. [The Error struct](errors.md): fields, boxing the source, extra data, errors
   without a source, and keeping internals private.
4. [Writing messages](messages.md): format strings, unnamed and named fields,
   paths, and custom expressions.
5. [Declaring sources](sources.md): standard errors, types that only implement
   `Debug` or `Display`, duplicate source types, and nested errors.
6. [Features and no_std](no-std.md): using `because` with `std`, with `alloc`,
   or without an allocator at all.
