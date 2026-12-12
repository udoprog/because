#[derive(because::Error)]
struct Error {
    message: Message,
    source: Option<Source>,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

#[derive(Debug, because::Source)]
enum Source {
    Nested(Error),
}

fn main() {}
