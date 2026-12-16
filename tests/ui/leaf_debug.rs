struct NoDebug;

#[derive(because::Error)]
enum Error {
    #[message("Failed")]
    Failed(NoDebug),
}

fn main() {}
