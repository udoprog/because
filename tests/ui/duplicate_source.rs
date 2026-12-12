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
    Read(std::io::Error),
    Write(std::io::Error),
    #[source(display)]
    Text(String),
    #[source(display)]
    OtherText(String),
}

fn main() {
    let _ = std::fs::read("a").context(Message);
}
