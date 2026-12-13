// A box has to be marked, also when it's hidden by an alias. Anything else about
// these is fine.

#[derive(because::Error)]
struct Plain {
    message: Box<PlainMessage>,
    source: Option<Source>,
}

type Alias = Box<AliasMessage>;

#[derive(because::Error)]
struct Aliased {
    #[message]
    what: Alias,
}

trait Local: std::fmt::Display {}

#[derive(because::Error)]
struct TraitObject {
    message: Box<dyn Local>,
}

#[derive(because::Message)]
#[message("Failed")]
struct PlainMessage;

#[derive(because::Message)]
#[message("Failed")]
struct AliasMessage;

#[derive(Debug, because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

fn main() {}
