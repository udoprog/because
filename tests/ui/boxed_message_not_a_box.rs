// What's in the brackets isn't in a box.

#[derive(because::Error)]
struct Error {
    #[error(boxed)]
    message: Wrapper<Message>,
}

struct Wrapper<T>(T);

#[derive(because::Message)]
#[message("Failed")]
struct Message;

fn main() {}
