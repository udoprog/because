#[derive(because::Message)]
enum Message {
    Missing,
    #[message("a")]
    #[message("b")]
    Duplicate,
    #[message(a)]
    NotString,
}

#[derive(Debug, because::Source)]
enum Source {
    Unit,
    Two(u32, u32),
    #[source(other)]
    Unknown(std::fmt::Error),
    #[source(debug, display)]
    Both(std::fmt::Error),
}

#[derive(because::Error)]
struct NoMessage {
    source: Option<Source>,
}

#[derive(because::Error)]
union NotStruct { a: u32 }

#[derive(because::Message)]
#[message("{0}")]
struct Generic<T>(T);

fn main() {}
