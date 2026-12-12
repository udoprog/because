#[derive(because::Error)]
struct MessageList {
    #[message("Failed")]
    what: Message,
}

#[derive(because::Error)]
struct SourceList {
    message: ListMessage,
    #[source(debug)]
    cause: Option<Source>,
}

#[derive(because::Error)]
struct SourceValue {
    message: ValueMessage,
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

#[derive(because::Message)]
#[message("Failed")]
struct ListMessage;

#[derive(because::Message)]
#[message("Failed")]
struct ValueMessage;

fn main() {}
