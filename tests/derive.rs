#![deny(warnings)]

use std::error::Error as _;
use std::fmt;
use std::num::{ParseFloatError, ParseIntError};

use because::Context;

/// A type which only implements `Debug`, like `JsValue`.
#[derive(Debug)]
struct Opaque(#[allow(dead_code)] &'static str);

mod error {
    // The derives must not conflict with the types they're used on.
    use because::{Error, Message, Source};

    use super::*;

    #[derive(Error)]
    pub struct Error {
        pub(super) message: Message,
        #[cfg(feature = "alloc")]
        source: Option<Box<Source>>,
        #[cfg(not(feature = "alloc"))]
        source: Option<Source>,
    }

    #[derive(Debug, PartialEq, Message)]
    pub enum Message {
        #[message("Unit")]
        Unit,
        #[message("Tuple {_0:?} {_1}")]
        Tuple(&'static str, u32),
        #[message("Named {value:>4}")]
        Named { value: u32, _unused: u32 },
        #[message("Arguments {} {len}", _0[0], len = _0.len())]
        Arguments(Vec<u32>),
        #[message("{{escaped}}")]
        Escaped,
        #[message("It's a \"quote\"\n")]
        Quote,
    }

    // Is private, even though the message isn't.
    #[derive(Debug, Source)]
    enum Source {
        Int(ParseIntError),
        Float(ParseFloatError),
        #[source(debug)]
        Opaque(Opaque),
        #[source(display)]
        Text(String),
        #[source(display, no_from)]
        #[allow(dead_code)]
        OtherText(String),
        // Recursive, so the source has to be boxed.
        #[cfg(feature = "alloc")]
        Nested(Error),
    }
}

use error::{Error, Message};

fn chain(error: &Error) -> Vec<String> {
    std::iter::successors(Some(error as &dyn std::error::Error), |e| (*e).source())
        .map(|e| e.to_string())
        .collect()
}

fn fail<E>(error: E) -> Result<(), E> {
    Err(error)
}

#[test]
fn messages() {
    #[track_caller]
    fn check(message: Message, expected: &str) {
        assert_eq!(message.to_string(), expected);
        assert_eq!(Error::from(message).to_string(), expected);
    }

    check(Message::Unit, "Unit");
    check(Message::Tuple("a", 1), "Tuple \"a\" 1");
    let named = Message::Named {
        value: 7,
        _unused: 1,
    };
    check(named, "Named    7");
    check(Message::Arguments(vec![5, 6]), "Arguments 5 2");
    check(Message::Escaped, "{escaped}");
}

#[test]
fn sources() {
    let error = "x".parse::<u32>().context(Message::Unit).unwrap_err();
    assert_eq!(error.message, Message::Unit);
    assert_eq!(chain(&error), ["Unit", "invalid digit found in string"]);
    assert!(error.source().unwrap().is::<ParseIntError>());

    let error = "x".parse::<f32>().context(Message::Unit).unwrap_err();
    assert!(error.source().unwrap().is::<ParseFloatError>());

    let error = fail(Opaque("a")).context(Message::Unit).unwrap_err();
    assert_eq!(chain(&error), ["Unit", "Opaque(\"a\")"]);

    let error = fail(String::from("text"))
        .context(Message::Unit)
        .unwrap_err();
    assert_eq!(chain(&error), ["Unit", "text"]);
}

#[test]
#[cfg(feature = "alloc")]
fn nested() {
    let error = "x".parse::<u32>().context(Message::Unit);
    let error = error.context(Message::Escaped).unwrap_err();
    let expected = ["{escaped}", "Unit", "invalid digit found in string"];
    assert_eq!(chain(&error), expected);
}

#[test]
fn option() {
    assert_eq!(Some(1).context(Message::Unit).unwrap(), 1);
    let error = None::<u32>.context(Message::Unit).unwrap_err();
    assert_eq!(chain(&error), ["Unit"]);
}

#[test]
fn with_context_success() {
    let mut calls = 0;
    let mut message = || {
        calls += 1;
        Message::Unit
    };

    Ok::<_, Opaque>(()).with_context(&mut message).unwrap();
    assert_eq!(Some(1).with_context(&mut message).unwrap(), 1);
    assert_eq!(calls, 0);
}

#[test]
fn with_context_failure() {
    let error = "x"
        .parse::<u32>()
        .with_context(|| Message::Unit)
        .unwrap_err();
    assert_eq!(chain(&error), ["Unit", "invalid digit found in string"]);

    let error = None::<u32>.with_context(|| Message::Unit).unwrap_err();
    assert_eq!(chain(&error), ["Unit"]);
}

#[test]
fn debug() {
    let error = Error::from(Message::Quote);
    let message = Message::Quote.to_string();
    assert_eq!(
        format!("{error:?}"),
        format!("Error {{ message: {message:?}, source: None }}")
    );

    let error = fail(Opaque("a")).context(Message::Unit).unwrap_err();
    assert_eq!(
        format!("{error:?}"),
        "Error { message: \"Unit\", source: Some(Opaque(Opaque(\"a\"))) }"
    );
}

#[test]
fn is_send_sync() {
    fn check<T: Send + Sync + 'static>() {}
    check::<Error>();
}

#[test]
fn custom_fields() {
    #[derive(because::Error)]
    struct Failure {
        #[message]
        what: What,
        #[source]
        r#why: Option<Why>,
        source: u32,
    }

    #[derive(because::Message)]
    #[message("Failed {0}", self.0)]
    struct What(u32);

    #[derive(Debug, because::Source)]
    enum Why {
        Fmt(fmt::Error),
    }

    let error = fail(fmt::Error).context(What(1)).unwrap_err();
    assert_eq!(error.source, 0);
    assert_eq!(error.to_string(), "Failed 1");
    assert!(error.source().unwrap().is::<fmt::Error>());
    assert_eq!(
        format!("{error:?}"),
        "Failure { what: \"Failed 1\", why: Some(Fmt(Error)), source: 0 }"
    );
}

/// The type of a field can refer to the error as `Self`, also where the message
/// is what's being implemented for.
#[test]
fn self_field() {
    #[derive(because::Error)]
    struct Error {
        message: Message,
        source: Option<Source>,
        related: Option<Box<Self>>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    struct Message;

    #[derive(Debug, because::Source)]
    enum Source {
        Fmt(fmt::Error),
    }

    let mut error = Error::from(Message);
    error.related = Some(Box::new(fail(fmt::Error).context(Message).unwrap_err()));
    assert!(error.source().is_none());
    assert!(error.related.unwrap().source().is_some());
}

/// Allowing a deprecated type where it's used has to be enough.
#[test]
fn deprecated_types() {
    #[deprecated]
    #[derive(Debug, Default)]
    struct Old;

    #[allow(deprecated)]
    #[derive(because::Error)]
    struct Error {
        message: Message,
        source: Option<Source>,
        #[allow(dead_code)]
        old: Old,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    struct Message;

    #[allow(deprecated)]
    #[derive(Debug, because::Source)]
    enum Source {
        #[source(debug, no_from)]
        #[allow(dead_code)]
        Old(Old),
        Fmt(fmt::Error),
    }

    let error = fail(fmt::Error).context(Message).unwrap_err();
    assert!(error.source().unwrap().is::<fmt::Error>());
    assert_eq!(
        format!("{error:?}"),
        "Error { message: \"Failed\", source: Some(Fmt(Error)), old: Old }"
    );
}

#[test]
fn uninhabited() {
    #[derive(because::Error)]
    struct Never {
        message: NeverMessage,
        source: Option<NeverSource>,
    }

    #[derive(because::Message)]
    enum NeverMessage {}

    #[derive(Debug, because::Source)]
    enum NeverSource {}

    fn check<T: std::error::Error>() {}
    check::<Never>();
}

/// Names used in the generated code must not conflict with the user's.
#[test]
#[allow(non_camel_case_types)]
fn name_clashes() {
    #[derive(because::Error)]
    struct __E {
        message: __E_,
        source: Option<__E__>,
        error: u32,
        f: u32,
    }

    #[derive(because::Message)]
    enum __E_ {
        #[message("{__f} {f} {}", __f + f)]
        Named { __f: u32, f: u32 },
        #[message("{message} {source} {error}")]
        Others {
            message: u32,
            source: u32,
            error: u32,
        },
    }

    #[derive(Debug, because::Source)]
    enum __E__ {
        Fmt(fmt::Error),
    }

    let error = fail(fmt::Error)
        .context(__E_::Named { __f: 1, f: 2 })
        .unwrap_err();
    assert_eq!(error.to_string(), "1 2 3");
    assert!(error.source().unwrap().is::<fmt::Error>());
    assert_eq!((error.error, error.f), (0, 0));

    let error = __E::from(__E_::Others {
        message: 1,
        source: 2,
        error: 3,
    });
    assert_eq!(error.to_string(), "1 2 3");
}

#[test]
fn from_macro() {
    macro_rules! message {
        ($name:ident, $field:ident, $($format:tt)*) => {
            #[derive(because::Message)]
            enum $name {
                #[message("Inner {__f} {_f}", _f = __f + 1)]
                Inner { __f: u32 },
                #[message("Tuple {_0} {}", _0 + 1)]
                Tuple(u32),
                #[message($($format)*)]
                Outer { $field: u32 },
            }
        };
    }

    message!(Message, f, "Outer {f} {}", f + 1);

    assert_eq!(Message::Inner { __f: 1 }.to_string(), "Inner 1 2");
    assert_eq!(Message::Tuple(1).to_string(), "Tuple 1 2");
    assert_eq!(Message::Outer { f: 1 }.to_string(), "Outer 1 2");
}

#[test]
fn types_from_macro() {
    macro_rules! declare {
        (
            $error:ident, $message:ident, $source:ident,
            $field:ident: $field_ty:ty,
            $variant:ident($cause:ty),
            $path:ident,
            $($format:tt)*
        ) => {
            #[derive(because::Error)]
            struct $error {
                #[message]
                what: $message,
                #[source]
                cause: Option<$source>,
                $field: $field_ty,
            }

            #[derive(because::Message)]
            enum $message {
                #[message("Inner {path}")]
                Inner { path: u32 },
                #[message($($format)*)]
                Outer { $path: u32 },
            }

            #[derive(Debug, because::Source)]
            enum $source {
                Fmt(fmt::Error),
                #[source(display)]
                Text(String),
                $variant($cause),
            }
        };
    }

    declare!(
        Failure, What, Why,
        count: u32,
        Int(ParseIntError),
        line,
        "Outer {line} {}", line + 1
    );

    let error = fail(fmt::Error)
        .context(What::Inner { path: 1 })
        .unwrap_err();
    assert_eq!(error.to_string(), "Inner 1");
    assert!(error.source().unwrap().is::<fmt::Error>());
    assert_eq!(error.count, 0);
    assert_eq!(
        format!("{error:?}"),
        "Failure { what: \"Inner 1\", cause: Some(Fmt(Error)), count: 0 }"
    );

    let error = "x"
        .parse::<u32>()
        .context(What::Outer { line: 1 })
        .unwrap_err();
    assert_eq!(error.to_string(), "Outer 1 2");
    assert!(error.source().unwrap().is::<ParseIntError>());

    let error = fail(String::from("text"))
        .context(What::Inner { path: 2 })
        .unwrap_err();
    assert_eq!(error.source().unwrap().to_string(), "text");
}

/// The types of the fields can be passed to a macro too.
#[test]
fn field_types_from_macro() {
    macro_rules! declare {
        ($message:ty, $source:ty) => {
            #[derive(because::Error)]
            struct Error {
                message: $message,
                source: $source,
            }
        };
    }

    declare!(Message, Option<Source>);

    #[derive(because::Message)]
    #[message("Failed")]
    struct Message;

    #[derive(Debug, because::Source)]
    enum Source {
        Fmt(fmt::Error),
    }

    let error = fail(fmt::Error).context(Message).unwrap_err();
    assert_eq!(error.message.to_string(), "Failed");
    assert!(error.source().unwrap().is::<fmt::Error>());
}

#[test]
fn without_source_field() {
    #[derive(because::Error)]
    struct Error {
        message: Message,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    struct Message;

    let error = None::<u32>.context(Message).unwrap_err();
    assert_eq!(error.to_string(), "Failed");
    assert!(error.source().is_none());
    assert_eq!(format!("{error:?}"), "Error { message: \"Failed\" }");

    let error = Error::from(Message);
    assert_eq!(error.message.to_string(), "Failed");
}

#[test]
fn boxed_error_as_source() {
    #[derive(because::Error)]
    struct Inner {
        message: InnerMessage,
        source: Option<InnerSource>,
    }

    #[derive(because::Message)]
    #[message("Inner")]
    struct InnerMessage;

    #[derive(Debug, because::Source)]
    enum InnerSource {
        Fmt(fmt::Error),
    }

    #[derive(because::Error)]
    struct Outer {
        message: OuterMessage,
        source: Option<OuterSource>,
    }

    #[derive(because::Message)]
    #[message("Outer")]
    struct OuterMessage;

    #[derive(Debug, because::Source)]
    enum OuterSource {
        Inner(Box<Inner>),
    }

    let inner = fail(fmt::Error).context(InnerMessage).unwrap_err();
    let error = fail(Box::new(inner)).context(OuterMessage).unwrap_err();

    assert_eq!(error.to_string(), "Outer");
    let source = error.source().unwrap();
    assert!(source.is::<Box<Inner>>());
    assert_eq!(source.to_string(), "Inner");
    assert!(source.source().unwrap().is::<fmt::Error>());
}

#[test]
fn debug_and_display_sources() {
    #[derive(Debug)]
    struct Status {
        #[allow(dead_code)]
        code: u32,
    }

    #[derive(Debug)]
    enum Fault {
        Busy,
    }

    struct Port {
        number: u16,
    }

    impl fmt::Display for Port {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "port {}", self.number)
        }
    }

    impl fmt::Debug for Port {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("not used")
        }
    }

    #[derive(because::Error)]
    struct Error {
        message: Message,
        source: Option<Source>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    struct Message;

    #[derive(Debug, because::Source)]
    enum Source {
        #[source(debug)]
        Number(u32),
        #[source(debug)]
        Struct(Status),
        #[source(debug)]
        Enum(Fault),
        #[source(debug)]
        Array([u8; 2]),
        #[source(debug)]
        Vector(Vec<u8>),
        #[source(display)]
        Char(char),
        #[source(display)]
        Custom(Port),
    }

    #[track_caller]
    fn check<E>(cause: E, expected: &str)
    where
        Result<(), E>: Context<(), Message>,
    {
        let error = fail(cause).context(Message).unwrap_err();
        assert_eq!(error.source().unwrap().to_string(), expected);
    }

    check(42u32, "42");
    check(Status { code: 1 }, "Status { code: 1 }");
    check(Fault::Busy, "Busy");
    check([1u8, 2], "[1, 2]");
    check(vec![3u8], "[3]");
    check('x', "x");
    check(Port { number: 80 }, "port 80");
}

#[test]
fn no_from() {
    #[derive(because::Error)]
    struct Error {
        message: Message,
        source: Option<Source>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    struct Message;

    #[derive(Debug, because::Source)]
    enum Source {
        Read(fmt::Error),
        #[source(no_from)]
        Write(fmt::Error),
        #[source(no_from)]
        Parse(ParseIntError),
    }

    // Would conflict with the derive if it implemented `From` for the variant.
    impl From<ParseIntError> for Source {
        fn from(error: ParseIntError) -> Self {
            Source::Parse(error)
        }
    }

    let error = fail(fmt::Error).context(Message).unwrap_err();
    assert!(matches!(error.source, Some(Source::Read(..))));

    let error = fail(fmt::Error)
        .map_err(Source::Write)
        .context(Message)
        .unwrap_err();
    assert!(matches!(error.source, Some(Source::Write(..))));
    assert!(error.source().unwrap().is::<fmt::Error>());

    let error = "x".parse::<u32>().context(Message).unwrap_err();
    assert!(matches!(error.source, Some(Source::Parse(..))));
    assert!(error.source().unwrap().is::<ParseIntError>());
}

/// Options can be combined in any way, and the arguments of the attributes can
/// come from a macro.
#[test]
fn attribute_forms() {
    macro_rules! declare {
        ($format:literal, $string:expr, $option:ident, $value:expr, $meta:meta) => {
            #[derive(because::Message)]
            enum Message {
                #[message($format, 1 + 1)]
                Literal,
                #[message($string)]
                Expr,
            }

            #[derive(Debug, because::Source)]
            enum Source {
                #[source($option)]
                Ident(u8),
                #[source($value, no_from)]
                Expr(u8),
                #[source($meta)]
                #[source(no_from)]
                Meta(u8),
            }
        };
    }

    declare!("Literal {}", "Expr", debug, display, debug);

    #[derive(because::Error)]
    struct Error {
        message: Message,
        source: Option<Source>,
    }

    let error = fail(1u8).context(Message::Literal).unwrap_err();
    assert_eq!(error.to_string(), "Literal 2");
    assert_eq!(error.source().unwrap().to_string(), "1");
    assert!(matches!(error.source, Some(Source::Ident(1))));

    for source in [Source::Expr(2), Source::Meta(2)] {
        let error = fail(source).context(Message::Expr).unwrap_err();
        assert_eq!(error.to_string(), "Expr");
        assert_eq!(error.source().unwrap().to_string(), "2");
    }
}

#[test]
fn raw_identifiers() {
    #[derive(because::Error)]
    struct r#Error {
        #[message]
        r#type: r#Message,
        #[source]
        r#move: Option<r#Source>,
        r#fn: u32,
    }

    #[derive(because::Message)]
    enum r#Message {
        #[message("{type}")]
        r#Named { r#type: u32 },
        #[message("{type:>3} {}", r#type + 1)]
        r#Arguments { r#type: u32 },
    }

    #[derive(Debug, because::Source)]
    enum r#Source {
        r#Fmt(fmt::Error),
    }

    let error = fail(fmt::Error)
        .context(Message::Named { r#type: 1 })
        .unwrap_err();
    assert_eq!(error.to_string(), "1");
    assert_eq!(error.r#fn, 0);
    assert_eq!(
        format!("{error:?}"),
        "Error { type: \"1\", move: Some(Fmt(Error)), fn: 0 }"
    );

    let message = Message::Arguments { r#type: 1 };
    assert_eq!(message.to_string(), "  1 2");
}

#[test]
fn raw_field_names() {
    #[derive(because::Error)]
    struct Error {
        r#message: Message,
        r#source: Option<Source>,
    }

    #[derive(because::Message)]
    #[message("Failed")]
    struct Message;

    #[derive(Debug, because::Source)]
    enum Source {
        Fmt(fmt::Error),
    }

    let error = fail(fmt::Error).context(Message).unwrap_err();
    assert_eq!(error.to_string(), "Failed");
    assert!(error.source().unwrap().is::<fmt::Error>());
    assert_eq!(
        format!("{error:?}"),
        "Error { message: \"Failed\", source: Some(Fmt(Error)) }"
    );
}

#[test]
fn disabled_variants() {
    #[derive(because::Error)]
    struct Error {
        message: Message,
        source: Option<Source>,
    }

    #[derive(because::Message)]
    enum Message {
        #[message("Failed")]
        Failed,
        #[cfg(any())]
        #[message("Disabled {_0}")]
        Disabled(DoesNotExist),
    }

    #[derive(Debug, because::Source)]
    enum Source {
        Fmt(fmt::Error),
        #[cfg(any())]
        Disabled(DoesNotExist),
    }

    let error = fail(fmt::Error).context(Message::Failed).unwrap_err();
    assert_eq!(error.to_string(), "Failed");
    assert!(error.source().unwrap().is::<fmt::Error>());
}
