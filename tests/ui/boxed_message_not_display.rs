// This is reported for the message, not for the box.

#[derive(because::Error)]
struct Error {
    #[error(boxed)]
    message: Box<Message>,
}

struct Message;

fn main() {}
