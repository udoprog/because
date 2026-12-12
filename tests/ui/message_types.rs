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
    #[message("Reading {0} as {0:?}")]
    Mixed(Opaque),
    #[message("Reading {0}")]
    Deref(Wrapper),
}

// Having something inside which can be displayed isn't enough.
struct Wrapper(String);

impl std::ops::Deref for Wrapper {
    type Target = String;

    fn deref(&self) -> &String {
        &self.0
    }
}

fn main() {}
