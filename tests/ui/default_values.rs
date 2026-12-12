#[derive(because::Error)]
struct Error {
    message: Message,
    retries: u32 = 3,
    attempts: u32 = 1 + 1,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

fn main() {}
