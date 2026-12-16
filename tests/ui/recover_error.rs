// Using an error after a mistake in it only reports the mistake.

use std::error::Error as _;

use because::Context;

mod default_value {
    #[derive(because::Error)]
    pub struct Error {
        pub message: Message,
        pub source: Option<Box<Source>>,
        pub retries: u32 = 3,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;

    #[derive(Debug, because::Source)]
    pub enum Source {
        ParseInt(std::num::ParseIntError),
    }
}

mod unclear_source {
    // Neither of these has to implement `Default` or `Debug`.
    pub struct NoTraits;

    #[derive(because::Error)]
    pub struct Error {
        pub message: Message,
        #[source]
        pub first: Option<NoTraits>,
        #[source]
        pub second: Option<NoTraits>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;
}

mod missing_message {
    #[derive(because::Error)]
    pub struct Error {
        pub what: &'static str,
    }
}

mod wrong_item {
    #[derive(because::Error)]
    pub enum Error {
        Failed,
    }
}

fn default_value() -> Result<u32, default_value::Error> {
    let number = "x".parse::<u32>().context(default_value::Message)?;
    None::<u32>.with_context(|| default_value::Message)?;
    Err(default_value::Message)?;
    Ok(number)
}

fn unclear_source() -> Result<u32, unclear_source::Error> {
    let number = "x".parse::<u32>().context(unclear_source::Message)?;
    std::fs::read("a").with_context(|| unclear_source::Message)?;
    Err(unclear_source::Message)?;
    Ok(number)
}

fn boxed() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    default_value()?;
    unclear_source()?;
    Err(missing_message::Error { what: "a" })?;
    Err(wrong_item::Error::Failed)?;
    Ok(())
}

fn print(error: impl std::error::Error) {
    println!("{error} {error:?} {}", error.to_string());
    println!("{:?}", error.source());
}

fn main() {
    print(default_value().unwrap_err());
    print(unclear_source().unwrap_err());
    print(missing_message::Error { what: "a" });
    print(wrong_item::Error::Failed);
    let _ = wrong_item::Error::Failed.source();
    let _ = boxed();
}

// An error with a message of its own and a mistake in it is still an error.
mod leaf_source {
    #[derive(because::Error)]
    pub struct Error {
        pub message: Message,
        pub source: Option<Source>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    pub struct Message;

    #[derive(Debug, because::Source)]
    pub enum Source {
        Leaf(super::wrong_item::Error),
    }

    pub fn context() -> Result<(), Error> {
        use because::Context;

        Err(super::wrong_item::Error::Failed).context(Message)
    }
}
