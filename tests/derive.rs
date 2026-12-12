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
