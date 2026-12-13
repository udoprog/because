// The box is only how the message is stored, so it's never one itself.

use because::Context;

#[derive(because::Error)]
struct Error {
    #[error(boxed)]
    message: Box<Message>,
    source: Option<Source>,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

#[derive(Debug, because::Source)]
enum Source {
    ParseInt(std::num::ParseIntError),
}

fn main() {
    let _ = "x".parse::<u32>().context(Box::new(Message));
    let _ = "x".parse::<u32>().with_context(|| Box::new(Message));
    let _ = None::<u32>.context(Box::new(Message));
    let _ = Error::from(Box::new(Message));
}
