// A message belongs to one error, however it's stored.

#[derive(because::Error)]
struct First {
    message: Message,
    source: Option<Source>,
}

#[derive(because::Error)]
struct Second {
    #[error(boxed)]
    message: Box<Message>,
    source: Option<Source>,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

#[derive(Debug, because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

fn main() {}
