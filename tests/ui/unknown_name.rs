#[derive(because::Message)]
enum Message {
    #[message("Reading {file}")]
    Reading { path: String },
    #[message("Writing {_1}")]
    Writing(String),
}

fn main() {}
