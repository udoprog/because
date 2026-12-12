#[derive(because::Error)]
struct Both {
    #[message]
    #[source]
    what: Message,
}

#[derive(because::Error)]
struct TwoMessages {
    #[message]
    first: Message,
    #[message]
    second: Message,
}

#[derive(because::Error)]
struct TwoSources {
    message: Message,
    #[source]
    first: Option<Source>,
    #[source]
    second: Option<Source>,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

#[derive(Debug, because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

fn main() {}
