#[derive(because::Error)]
struct NotOptional {
    message: A,
    source: Source,
}

#[derive(because::Error)]
struct NotSource {
    message: B,
    source: Option<std::fmt::Error>,
}

#[derive(because::Message)]
#[message("A")]
struct A;

#[derive(because::Message)]
#[message("B")]
struct B;

#[derive(Debug, because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

fn main() {}
