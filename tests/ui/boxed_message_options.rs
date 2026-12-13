#[derive(because::Error)]
struct Bare {
    #[error]
    message: Box<BareMessage>,
}

#[derive(because::Error)]
struct Empty {
    #[error()]
    message: Box<EmptyMessage>,
}

#[derive(because::Error)]
struct Value {
    #[error = "boxed"]
    message: Box<ValueMessage>,
}

#[derive(because::Error)]
struct Brackets {
    #[error[boxed]]
    message: Box<BracketsMessage>,
}

#[derive(because::Error)]
struct Unknown {
    #[error(box, "boxed", boxed = true, boxed(true), std::boxed,,)]
    message: Box<UnknownMessage>,
}

#[derive(because::Error)]
struct Twice {
    #[error(boxed, boxed)]
    message: Box<TwiceMessage>,
}

#[derive(because::Error)]
struct TwoAttributes {
    #[error(boxed)]
    #[error(boxed)]
    message: Box<TwoAttributesMessage>,
}

// Only the first one is wrong.
#[derive(because::Error)]
struct OneWrong {
    #[error(source, boxed)]
    message: Box<OneWrongMessage>,
}

#[derive(because::Error)]
#[error(boxed)]
struct OnStruct {
    message: Box<OnStructMessage>,
}

#[derive(because::Error)]
#[error(boxed)]
enum OnEnum {}

#[derive(because::Error)]
struct OnSource {
    message: OnSourceMessage,
    #[error(boxed)]
    source: Option<Box<Source>>,
}

#[derive(because::Error)]
struct OnOther {
    #[message]
    what: OnOtherMessage,
    #[error(boxed)]
    message: Box<u32>,
}

// It doesn't say that the field is the message.
#[derive(because::Error)]
struct NoMessage {
    #[error(boxed)]
    what: Box<NoMessageMessage>,
}

// The mistake in the option is reported without a message too.
#[derive(because::Error)]
struct WrongWithoutMessage {
    #[error(box)]
    what: Box<WrongWithoutMessageMessage>,
}

#[derive(because::Message)]
#[message("Failed")]
struct BareMessage;

#[derive(because::Message)]
#[message("Failed")]
struct EmptyMessage;

#[derive(because::Message)]
#[message("Failed")]
struct ValueMessage;

#[derive(because::Message)]
#[message("Failed")]
struct BracketsMessage;

#[derive(because::Message)]
#[message("Failed")]
struct UnknownMessage;

#[derive(because::Message)]
#[message("Failed")]
struct TwiceMessage;

#[derive(because::Message)]
#[message("Failed")]
struct TwoAttributesMessage;

#[derive(because::Message)]
#[message("Failed")]
struct OneWrongMessage;

#[derive(because::Message)]
#[message("Failed")]
struct OnStructMessage;

#[derive(because::Message)]
#[message("Failed")]
struct OnSourceMessage;

#[derive(because::Message)]
#[message("Failed")]
struct OnOtherMessage;

#[derive(because::Message)]
#[message("Failed")]
struct NoMessageMessage;

#[derive(because::Message)]
#[message("Failed")]
struct WrongWithoutMessageMessage;

#[derive(Debug, because::Source)]
enum Source {
    Fmt(std::fmt::Error),
}

fn main() {}
