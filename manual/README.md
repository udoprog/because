# The because manual

Welcome! **because** is a Rust crate for errors that carry two things: what the
library was doing when something failed, and what went wrong underneath.

Where `anyhow` is a dynamic container for any error chain in applications,
`because` mimics that pattern statically so it is suitable for libraries. You
keep the **message** and the **source** as separate types, any message pairs
with any source, and you attach the message at the call site where an operation
fails:

```rust
use std::path::Path;
use because::Context;

fn read_port(path: &Path) -> Result<u16, Error> {
    let config = std::fs::read_to_string(path)
        .with_context(|| Message::Reading(path.to_owned()))?;
    let port = config
        .trim()
        .strip_prefix("port=")
        .context(Message::MissingPort)?;
    port.parse()
        .with_context(|| Message::ParsingPort(port.to_owned()))
}
```

## Getting started

1. [Getting started](getting-started.md): add `because` to a crate, declare your
   first error, and attach context to `Result` and `Option`.
2. [Why because?](why-because.md): how separating messages from sources changes
   error handling, and when to reach for `because`, `thiserror` or `anyhow`.

## Reference

3. [The Error struct](errors.md): fields, boxing the source, extra data, errors
   without a source, errors to match on, and keeping internals private.
4. [Writing messages](messages.md): best practices, format strings, unnamed and
   named fields, paths, and custom expressions.
5. [Declaring sources](sources.md): standard errors, types that only implement
   `Debug` or `Display`, duplicate source types, and nested errors.
6. [Features and no_std](no-std.md): using `because` with `std`, with `alloc`,
   or without an allocator at all.
