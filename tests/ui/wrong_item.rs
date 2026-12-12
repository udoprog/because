#[derive(because::Error)]
struct Tuple(Message);

#[derive(because::Message)]
union Message {
    a: u32,
}

#[derive(because::Source)]
struct Source {
    error: std::fmt::Error,
}

fn main() {}
