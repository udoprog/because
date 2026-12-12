#[derive(because::Error)]
#[message("Failed")]
struct MessageOnError {
    message: OnEnum,
}

#[derive(because::Error)]
#[source]
struct SourceOnError {
    message: Message,
    source: Option<DebugOnEnum>,
}

#[derive(because::Message)]
#[message("Failed")]
enum OnEnum {
    #[message("Reading")]
    Reading,
    Missing,
}

#[derive(because::Message)]
#[message("Failed")]
enum OnEmptyEnum {}

#[derive(because::Message)]
enum OnVariantField {
    #[message("Reading {path}")]
    Reading {
        #[message("path")]
        path: String,
    },
}

#[derive(because::Message)]
#[message("Reading {0}")]
struct OnStructField(#[message] String);

#[derive(Debug, because::Source)]
#[source(debug)]
enum DebugOnEnum {
    Code(u32),
}

#[derive(Debug, because::Source)]
enum OnSourceField {
    Code(#[source(debug)] u32),
}

#[derive(because::Message)]
#[message("Failed")]
struct Message;

fn main() {}
