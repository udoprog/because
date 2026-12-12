// Using types with generic parameters or `where` clauses only reports those.

use std::fmt::Debug;
use std::io;

use because::Context;

mod types {
    use super::*;

    #[derive(because::Error)]
    pub struct Error<T, const N: usize = 1>
    where
        T: Debug + 'static,
    {
        pub message: Message<T, N>,
        pub source: Option<Box<Source<T>>>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message<T, const N: usize>(pub [T; N])
    where
        T: Debug + 'static;

    // `Other` could be an `io::Error` too, and `Nested` the same as `Number`, so
    // neither of them is converted.
    #[derive(Debug, because::Source)]
    pub enum Source<T: Debug + 'static> {
        Io(io::Error),
        Other(T),
        Number(Box<Source<u32>>),
        Nested(Box<Self>),
    }
}

mod lifetime {
    #[derive(because::Error)]
    pub struct Error<'a> {
        pub message: Message<'a>,
        pub source: Option<Source<'a>>,
    }

    #[derive(because::Message)]
    #[message("Failed {0}")]
    pub struct Message<'a>(pub &'a str);

    #[derive(Debug, because::Source)]
    pub enum Source<'a> {
        Text(&'a str),
    }
}

// The message can't be used to find the error, since it doesn't have the same
// parameters.
mod unused {
    use super::*;

    #[derive(because::Error)]
    pub struct Error<'a, T: ?Sized + 'static> {
        pub message: Message,
        pub source: Option<Source<'a, T>>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;

    #[derive(Debug, because::Source)]
    pub enum Source<'a, T: ?Sized + 'static> {
        Other(&'a T),
        Static(&'static T),
        Io(io::Error),
    }
}

// These would conflict with the conversion of every type into itself, or aren't
// allowed for a type from another crate.
#[derive(because::Error)]
struct Projection<I: Iterator> {
    message: I::Item,
}

#[derive(because::Error)]
struct Boxed<T> {
    message: Box<T>,
}

#[derive(because::Error)]
struct Borrowed<'a, T> {
    message: &'a T,
}

fn types() -> Result<(), types::Error<u32, 2>> {
    std::fs::read("a").context(types::Message([1, 2]))?;
    None::<u32>.context(types::Message([1, 2]))?;
    Err(types::Message([1, 2]))?;
    Ok(())
}

fn lifetime() -> Result<(), lifetime::Error<'static>> {
    Err::<(), _>("text").context(lifetime::Message("a"))?;
    Err(lifetime::Message("a"))?;
    Ok(())
}

fn unused() -> Result<(), unused::Error<'static, str>> {
    Err(unused::Message)?;
    Ok(())
}

fn boxed() -> Result<(), Box<dyn std::error::Error>> {
    types()?;
    lifetime()?;
    unused()?;
    Err(Projection::<std::ops::Range<u32>> { message: 1 })?;
    Err(Boxed::from(Box::new(1)))?;
    Err(Borrowed::from(&1))?;
    Ok(())
}

fn print(error: impl std::error::Error) {
    println!("{error} {error:?} {:?}", error.source());
}

fn main() {
    print(types().unwrap_err());
    print(lifetime().unwrap_err());
    print(unused().unwrap_err());
    println!("{}", types::Message([1, 2]));
    let _ = boxed();
}
