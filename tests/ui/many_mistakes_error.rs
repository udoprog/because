#[derive(because::Error)]
// With #[message("...")] here, this would be an error with a message of its own.
#[source]
struct Error<T>
where
    T: Copy,
{
    #[message("Failed")]
    #[source]
    what: Message,
    #[message]
    other: Message,
    #[source(debug)]
    #[source = "cause"]
    cause: Option<Source>,
    extra: T,
}

#[derive(because::Error)]
#[source(debug)]
struct MissingMessage<T> {
    #[source(display)]
    #[source]
    cause: Option<Source>,
    extra: T,
}

#[derive(because::Error)]
#[source]
struct Tuple<T>(#[message("Failed")] Message, #[source(debug)] T);

#[derive(because::Error)]
#[source]
#[message]
enum Enum<T> {
    Other(T),
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

#[derive(Debug, because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

fn main() {}
