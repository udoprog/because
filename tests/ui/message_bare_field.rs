// Could be anything that is in scope, so the compiler has to find out.
#[derive(because::Message)]
enum Message {
    #[message("Reading {}", usize::max(path.len(), 1))]
    Reading { path: String },
    #[message("Writing {}", "a".repeat(len))]
    Writing { len: usize },
}

fn main() {}
