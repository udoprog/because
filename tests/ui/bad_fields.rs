#[derive(because::Error)]
struct NotDebug {
    message: A,
    source: Option<Source>,
}

#[derive(because::Error)]
struct NotDefault {
    message: B,
    extra: Extra,
}

#[derive(because::Error)]
struct NotDisplay {
    message: C,
}

#[derive(because::Message)]
#[message("A")]
struct A;

#[derive(because::Message)]
#[message("B")]
struct B;

struct C;

#[derive(because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

#[derive(Debug)]
struct Extra;

fn main() {}
