// Using a message after a mistake in it only reports the mistake.

use because::Context;

#[derive(because::Error)]
struct Error {
    message: Message,
    source: Option<Source>,
}

#[derive(because::Message)]
enum Message {
    Missing,
    #[message("Reading {1}")]
    Reading(&'static str),
    #[message("Fine")]
    Fine,
}

#[derive(Debug, because::Source)]
enum Source {
    Io(std::io::Error),
}

#[derive(because::Error)]
struct UnionError {
    message: Union,
}

#[derive(because::Message)]
union Union {
    number: u32,
}

fn read() -> Result<Vec<u8>, Error> {
    let bytes = std::fs::read("a").context(Message::Reading("a"))?;
    bytes.first().context(Message::Missing)?;
    Err(Message::Fine)?;
    Ok(bytes)
}

fn boxed() -> Result<(), Box<dyn std::error::Error>> {
    read()?;
    None::<u32>.context(Union { number: 1 })?;
    Ok(())
}

fn main() {
    println!("{} {}", Message::Missing, Message::Fine.to_string());
    println!("{}", Union { number: 1 });

    let error = read().unwrap_err();
    println!("{error} {error:?}");
    let _ = boxed();
}
