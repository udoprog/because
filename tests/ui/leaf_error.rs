#[derive(because::Error)]
enum MissingMessage {
    #[message("Reading")]
    Reading,
    Missing,
}

#[derive(because::Error)]
enum ThiserrorStyle {
    #[error("Reading")]
    Reading,
    #[message("Writing")]
    #[error("Writing")]
    Writing,
}

#[derive(because::Error)]
#[error(boxed)]
enum OptionsOnEnum {
    #[message("Reading")]
    Reading(#[error(boxed)] Box<u32>),
}

#[derive(because::Error)]
#[message("Failed")]
struct MessageField {
    message: Message,
}

#[derive(because::Error)]
#[message("Failed")]
struct SourceField {
    source: Option<std::fmt::Error>,
}

#[derive(because::Error)]
#[message("Failed")]
#[source]
struct SourceOnStruct {
    #[source]
    cause: Option<std::fmt::Error>,
    #[message]
    marked: Message,
}

#[derive(because::Error)]
enum SourceInVariant {
    #[message("Reading")]
    #[source]
    Reading(std::fmt::Error),
    #[message("Writing")]
    Writing(#[source] std::fmt::Error),
    #[message("Parsing")]
    Parsing { source: std::fmt::Error },
    #[message("Copying {message}")]
    Copying { message: &'static str },
}

#[derive(because::Error)]
#[message]
struct BareMessage;

#[derive(because::Message)]
#[message("Failed")]
struct Message;

fn main() {}
