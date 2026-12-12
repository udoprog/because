struct Opaque;

#[derive(because::Message)]
enum Message {
    #[message("Reading {0} from {1}")]
    Number(String, Opaque),
    #[message("Reading {} from {:?}")]
    Next(String, Opaque),
    #[message("Reading {path}")]
    Name { path: Opaque },
    #[message("Reading {1}")]
    Skipping(String, Opaque),
    #[message("Reading {}", .0)]
    Argument(Opaque),
    #[message("Reading {}", .0.path())]
    Method(Opaque),
}

fn main() {}
