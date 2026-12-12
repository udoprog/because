use because::Context;

#[derive(because::Error)]
struct Error {
    message: Message,
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

fn main() {
    let _ = "x".parse::<u32>().context(Message);
}
