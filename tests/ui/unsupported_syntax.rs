#[derive(because::Error)]
struct Error {
    message: Message,
    unsafe count: u32,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

fn main() {}
