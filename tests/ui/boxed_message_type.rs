// The type of the message is taken from how the box is written.

type Alias = Box<AliasMessage>;

#[derive(because::Error)]
struct Aliased {
    #[error(boxed)]
    message: Alias,
}

#[derive(because::Error)]
struct NotBoxed {
    #[error(boxed)]
    message: PlainMessage,
}

#[derive(because::Error)]
struct NotPath {
    #[error(boxed)]
    message: (TupleMessage,),
}

#[derive(because::Error)]
struct TwoArguments {
    #[error(boxed)]
    message: Pair<FirstMessage, SecondMessage>,
}

struct Pair<A, B>(A, B);

#[derive(because::Message)]
#[message("Failed")]
struct AliasMessage;

#[derive(because::Message)]
#[message("Failed")]
struct PlainMessage;

#[derive(because::Message)]
#[message("Failed")]
struct TupleMessage;

#[derive(because::Message)]
#[message("Failed")]
struct FirstMessage;

#[derive(because::Message)]
#[message("Failed")]
struct SecondMessage;

fn main() {}
