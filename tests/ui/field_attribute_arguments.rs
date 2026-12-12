#[derive(because::Error)]
struct MessageList {
    #[message("Failed")]
    what: Message,
}

#[derive(because::Error)]
struct SourceList {
    message: Message,
    #[source(debug)]
    cause: Option<Source>,
}

#[derive(because::Error)]
struct SourceValue {
    message: Message,
    #[source = "cause"]
    cause: Option<Source>,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

#[derive(Debug, because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

fn main() {}
