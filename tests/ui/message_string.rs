#[derive(because::Message)]
enum Message {
    #[message("Reading {0")]
    Unclosed(String),
    #[message("Reading {0 and {0} and {")]
    UnclosedTwice(String),
    #[message("Reading 0} and {0}")]
    Unopened(String),
    #[message("Reading { 0 } and {0 1} and {0-1}")]
    Placeholder(String),
    #[message("Reading {0:y} and {0:>4d} and {0:5 $}")]
    Type(String),
    #[message("Reading {0:100000} and {0:.100000}")]
    TooLarge(String),
    #[message("Größe {0:ü} und {é}")]
    NotAscii(String),
    #[message("Reading"suffix)]
    Suffix(String),
}

fn main() {}
