// Using a source after a mistake in it only reports the mistake.

use std::error::Error as _;
use std::fmt;
use std::io;
use std::num::{ParseFloatError, ParseIntError};

use because::Context;

#[derive(because::Error)]
struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

#[derive(Debug, because::Source)]
enum Source {
    Read(io::Error),
    Write(io::Error),
    // Meant as `no_from`, so converting this would conflict with the above.
    #[source(nofrom)]
    Close(std::io::Error),
    #[source(debug, display)]
    ParseInt(ParseIntError),
    #[source(dbg)]
    Text(&'static str),
    ParseFloat {
        error: ParseFloatError,
    },
    Utf8(#[source(debug)] std::str::Utf8Error),
    Unit,
}

#[derive(because::Error)]
struct StructError {
    message: StructMessage,
    source: Option<Struct>,
}

#[derive(because::Message)]
#[message("Failed")]
struct StructMessage;

#[derive(Debug, because::Source)]
struct Struct {
    error: fmt::Error,
}

fn all() -> Result<(), Error> {
    std::fs::read("a").context(Message)?;
    "x".parse::<u32>().context(Message)?;
    "x".parse::<f32>().context(Message)?;
    std::str::from_utf8(b"\xff").context(Message)?;
    Err::<(), _>("text").context(Message)?;
    Err::<(), _>(Source::Unit).context(Message)?;
    Ok(())
}

fn boxed() -> Result<(), Box<dyn std::error::Error>> {
    all()?;
    None::<u32>.context(StructMessage)?;
    Ok(())
}

fn main() {
    let error = all().unwrap_err();
    println!("{error} {error:?} {:?}", error.source());

    let error = StructError::from(StructMessage);
    println!("{error} {error:?} {:?}", error.source());

    let _ = boxed();
}
