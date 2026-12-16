#[derive(because::Error)]
struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

struct Opaque;

#[derive(because::Source)]
enum Source {
    Text(String),
    Path(std::vec::Vec<u8>),
    Sync(Box<dyn std::error::Error + Sync>),
    #[source(debug)]
    Debug(Opaque),
    #[source(display)]
    Display(std::vec::Vec<u32>),
    #[source(deref)]
    DerefPath(std::path::PathBuf),
    #[source(deref)]
    DerefError(Box<std::fmt::Error>),
    #[source(deref)]
    NoDeref(std::fmt::Error),
}

impl std::fmt::Debug for Source {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

fn main() {}
