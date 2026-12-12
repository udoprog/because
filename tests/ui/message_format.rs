#[derive(because::Message)]
enum Message {
    #[message]
    Bare,
    #[message()]
    Empty,
    #[message = "Failed"]
    Value,
    #[message["Failed"]]
    Brackets,
    #[message { "Failed" }]
    Braces,
    #[message(Failed)]
    Ident,
    #[message(b"Failed")]
    Bytes,
    #[message(concat!("Fai", "led"))]
    Macro,
    #[message(, 1)]
    Comma,
    #[message("Failed" "twice")]
    NoComma,
    #[r#message(1)]
    Raw,
}

fn main() {}
