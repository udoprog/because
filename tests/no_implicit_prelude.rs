//! The derives have to work without anything being in scope.

#![no_implicit_prelude]
#![deny(warnings)]

#[derive(::because::Error)]
struct Error {
    message: Message,
    source: ::core::option::Option<Source>,
    attempts: u32,
}

#[derive(::because::Error)]
struct Boxed {
    #[error(boxed)]
    message: ::std::boxed::Box<BoxedMessage>,
}

#[derive(::because::Message)]
#[message("Boxed")]
struct BoxedMessage;

#[derive(::because::Message)]
enum Message {
    #[message("Unit")]
    Unit,
    #[message("Tuple {0}")]
    Tuple(u32),
    #[message("Named {value} {}", .value.wrapping_add(1))]
    Named { value: u32 },
    #[cfg(feature = "std")]
    #[message("Path {0}")]
    Path(::std::path::PathBuf),
}

#[derive(::core::fmt::Debug, ::because::Source)]
enum Source {
    Fmt(::core::fmt::Error),
    #[source(debug)]
    Debug(u32),
    #[source(display)]
    Display(char),
}

#[::core::prelude::v1::test]
fn derives() {
    use ::because::Context as _;
    use ::core::error::Error as _;
    use ::core::option::Option::None;
    use ::core::result::Result::Err;
    use ::std::string::ToString as _;

    let error = Err::<(), _>(::core::fmt::Error)
        .context(Message::Unit)
        .unwrap_err();
    ::core::assert_eq!(error.to_string(), "Unit");
    ::core::assert!(error.source().is_some());
    ::core::assert_eq!(error.attempts, 0);

    let error = Err::<(), _>(1u32).context(Message::Tuple(2)).unwrap_err();
    ::core::assert_eq!(error.to_string(), "Tuple 2");
    ::core::assert!(error.source().is_some());

    let error = Err::<(), _>('x')
        .with_context(|| Message::Named { value: 1 })
        .unwrap_err();
    ::core::assert_eq!(error.to_string(), "Named 1 2");
    ::core::assert!(::std::format!("{error:#?}").starts_with("Error {"));

    let error = None::<u32>.context(Message::Unit).unwrap_err();
    ::core::assert!(error.source().is_none());

    let error = None::<u32>.context(BoxedMessage).unwrap_err();
    ::core::assert_eq!(error.to_string(), "Boxed");

    #[cfg(feature = "std")]
    {
        use ::core::convert::From as _;

        let path = ::std::path::PathBuf::from("a");
        ::core::assert_eq!(Message::Path(path).to_string(), "Path a");
    }
}
