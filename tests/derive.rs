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
        #[message("Tuple {0:?} {1}")]
        Tuple(&'static str, u32),
        #[message("Named {value:>4}")]
        Named { value: u32, _unused: u32 },
        #[message("Arguments {} {len}", .0[0], len = .0.len())]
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

/// Joins lines, to compare with multi-line output.
fn lines(lines: &[&str]) -> String {
    lines.join("\n")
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
fn unnamed_fields() {
    #[derive(because::Message)]
    enum Message {
        #[message("{} then {}")]
        Next(u32, u32),
        #[message("{1} then {0} then {1:?}")]
        Number(u32, &'static str),
        #[message("{} {1} {} {}")]
        Mixed(u32, u32, u32),
        // Those that are skipped don't have to implement anything.
        #[message("{{{3}}} {1:02} é{3:?}")]
        Skipped(Opaque, u32, Opaque, char),
        #[message("{} {2}")]
        SkippedAfterNext(u32, Opaque, u32),
        #[message("{} {1} {sum}", sum = .0 + .1)]
        NamedArgument(u32, u32),
        #[message("{} {}", .1, .0 + 1)]
        Arguments(u32, u32),
        #[message("Nothing")]
        Unused(Opaque),
    }

    #[derive(because::Message)]
    #[message("{} and {1}")]
    struct Struct(u32, char);

    assert_eq!(Message::Next(1, 2).to_string(), "1 then 2");
    assert_eq!(Message::Number(1, "a").to_string(), "a then 1 then \"a\"");
    assert_eq!(Message::Mixed(1, 2, 3).to_string(), "1 2 2 3");

    let message = Message::Skipped(Opaque("a"), 1, Opaque("b"), 'c');
    assert_eq!(message.to_string(), "{c} 01 é'c'");

    let message = Message::SkippedAfterNext(1, Opaque("a"), 2);
    assert_eq!(message.to_string(), "1 2");

    assert_eq!(Message::NamedArgument(1, 2).to_string(), "1 2 3");
    assert_eq!(Message::Arguments(1, 2).to_string(), "2 2");
    assert_eq!(Message::Unused(Opaque("a")).to_string(), "Nothing");
    assert_eq!(Struct(1, 'a').to_string(), "1 and a");
}

#[test]
fn named_fields() {
    const MAX: u32 = 5;

    #[derive(because::Message)]
    enum Message {
        #[message("{b} {a} {b:?}")]
        Fields { a: u32, b: char },
        #[message("{0} {a} {} {1}", .a + 1, MAX)]
        Positional { a: u32 },
        #[message("{a} of {max}", max = MAX)]
        Named { a: u32 },
        // The argument is the one that counts.
        #[message("{path}", path = .path.display())]
        Replaced { path: std::path::PathBuf },
        #[message("{0} {0} {}", MAX)]
        Unit,
        #[message("{0}", MAX)]
        Empty(),
    }

    #[derive(because::Message)]
    #[message("{a:?} {len}", len = .a.len())]
    struct Struct {
        a: &'static str,
    }

    assert_eq!(Message::Fields { a: 1, b: 'b' }.to_string(), "b 1 'b'");
    assert_eq!(Message::Positional { a: 1 }.to_string(), "2 1 2 5");
    assert_eq!(Message::Named { a: 1 }.to_string(), "1 of 5");

    let path = "a/b".into();
    assert_eq!(Message::Replaced { path }.to_string(), "a/b");
    assert_eq!(Message::Unit.to_string(), "5 5 5");
    assert_eq!(Message::Empty().to_string(), "5");
    assert_eq!(Struct { a: "a" }.to_string(), "\"a\" 1");
}

#[test]
fn format_specs() {
    #[derive(because::Message)]
    enum Message {
        #[message("{0:>4}|{0:<4}|{0:^4}|{0:04}|{0:+}|{0:#x}|{0:#?}|{0:02X?}|{0 }")]
        Flags(u32),
        // The fill can be any character, also the ones with another meaning.
        #[message("{0:}>3}|{0:{<3}|{0:>>3}|{0:é^3}")]
        Fill(u32),
        #[message("{0:1$}|{0:>1$.2$}|{0:.2$}")]
        Numbers(f32, usize, usize),
        #[message("{0:2$}|{2}")]
        SkippedNumbers(u32, Opaque, usize),
        #[message("{:.*}|{}")]
        NextPrecision(usize, f32, u32),
        #[message("{value:width$.precision$}|{value:>0width$}")]
        Names {
            value: f32,
            width: usize,
            precision: usize,
        },
        #[message("{:1$}|{:>width$}", .value, 4, width = .width)]
        Arguments { value: f32, width: usize },
        #[message("{0:e}|{0:E}|{1:b}|{1:o}|{1:x}|{1:X}")]
        Types(f32, u32),
    }

    let message = Message::Flags(10);
    let expected = "  10|10  | 10 |0010|+10|0xa|10|0A|10";
    assert_eq!(message.to_string(), expected);

    assert_eq!(Message::Fill(1).to_string(), "}}1|1{{|>>1|é1é");

    let message = Message::Numbers(1.25, 5, 1);
    assert_eq!(message.to_string(), " 1.25|  1.2|1.2");

    let message = Message::SkippedNumbers(1, Opaque("a"), 3);
    assert_eq!(message.to_string(), "  1|3");

    let message = Message::NextPrecision(1, 1.25, 2);
    assert_eq!(message.to_string(), "1.2|2");

    let message = Message::Names {
        value: 1.25,
        width: 5,
        precision: 1,
    };
    assert_eq!(message.to_string(), "  1.2|01.25");

    let message = Message::Arguments {
        value: 1.5,
        width: 3,
    };
    assert_eq!(message.to_string(), " 1.5|  4");

    let message = Message::Types(1.5, 10);
    assert_eq!(message.to_string(), "1.5e0|1.5E0|1010|12|a|A");
}

#[test]
#[cfg(feature = "std")]
fn paths() {
    use std::path::{Path, PathBuf};
    use std::sync::LazyLock;

    static PATH: LazyLock<&Path> = LazyLock::new(|| Path::new("a/b"));
    static PATH_BUF: LazyLock<PathBuf> = LazyLock::new(|| PathBuf::from("d"));

    #[derive(because::Message)]
    enum Message {
        #[message("Reading {0}")]
        Reading(PathBuf),
        #[message("Writing {path}")]
        Writing { path: &'static Path },
        #[message("Copying {} to {}, {} of {}")]
        Copying(&'static Path, PathBuf, u32, &'static str),
        #[message("Moving {from} to {to} as {user} ({reason})")]
        Moving {
            from: PathBuf,
            to: &'static &'static Path,
            user: &'static &'static str,
            reason: String,
        },
        #[message("Removing {1}")]
        Skipped(Opaque, &'static PathBuf),
    }

    #[derive(because::Message)]
    #[message("Opening {0}")]
    struct Struct(PathBuf);

    let message = Message::Reading(PathBuf::from("a/b"));
    assert_eq!(message.to_string(), "Reading a/b");

    let path = Path::new("a/b");
    assert_eq!(Message::Writing { path }.to_string(), "Writing a/b");

    let message = Message::Copying(path, PathBuf::from("c"), 1, "2");
    assert_eq!(message.to_string(), "Copying a/b to c, 1 of 2");

    let message = Message::Moving {
        from: PathBuf::from("c"),
        to: &PATH,
        user: &"me",
        reason: String::from("full"),
    };
    assert_eq!(message.to_string(), "Moving c to a/b as me (full)");

    let message = Message::Skipped(Opaque("a"), &PATH_BUF);
    assert_eq!(message.to_string(), "Removing d");

    let message = Struct(PathBuf::from("a"));
    assert_eq!(message.to_string(), "Opening a");
}

#[test]
#[cfg(feature = "std")]
fn pointers_to_paths() {
    use std::borrow::Cow;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::sync::Arc;

    #[derive(because::Message)]
    enum Message {
        #[message("{0} {1} {2}")]
        Owned(Box<Path>, Rc<Path>, Arc<Path>),
        #[message("{0} {1}")]
        Cow(Cow<'static, Path>, Cow<'static, Path>),
        #[message("{0} {1}")]
        Nested(Box<PathBuf>, Arc<Box<Path>>),
    }

    let a = Path::new("a");

    let message = Message::Owned(a.into(), Path::new("b").into(), Path::new("c").into());
    assert_eq!(message.to_string(), "a b c");

    let message = Message::Cow(a.into(), PathBuf::from("b").into());
    assert_eq!(message.to_string(), "a b");

    let message = Message::Nested(
        Box::new(PathBuf::from("a")),
        Arc::new(Path::new("b").into()),
    );
    assert_eq!(message.to_string(), "a b");
}

/// The other ways to format a path aren't affected by it being displayed.
#[test]
#[cfg(feature = "std")]
fn path_format_specs() {
    use std::path::{Path, PathBuf};

    #[derive(because::Message)]
    enum Message {
        #[message("{0:>4}|{0:<4}|{0:-^5}|{0:.1}|{0:>1$}|{1}")]
        Aligned(PathBuf, usize),
        #[message("{path} {path:?} {path:>6?}")]
        Mixed { path: &'static Path },
        #[message("{0:?}")]
        Debug(PathBuf),
        #[message("{0} {0:p}")]
        Pointer(&'static Path),
    }

    let message = Message::Aligned(PathBuf::from("a/b"), 5);
    assert_eq!(message.to_string(), " a/b|a/b |-a/b-|a|  a/b|5");

    let path = Path::new("a/b");
    let expected = format!("a/b {path:?} {path:>6?}");
    assert_eq!(Message::Mixed { path }.to_string(), expected);

    let message = Message::Debug(PathBuf::from("a"));
    assert_eq!(message.to_string(), "\"a\"");

    let expected = format!("a/b {path:p}");
    assert_eq!(Message::Pointer(path).to_string(), expected);
}

/// Everything which isn't a path is formatted as it is, with or without `std`.
#[test]
fn fields_which_are_not_paths() {
    #[derive(because::Message)]
    enum Message {
        #[message("{0} {0:?} {1} {2}")]
        Strings(String, &'static str, &'static &'static str),
        #[message("{0} {1} {2}")]
        Boxed(Box<str>, Box<dyn fmt::Display>, &'static dyn fmt::Display),
        #[message("{0:?} {1}")]
        OnlyDebug(Opaque, u32),
        #[message("{0} {0:>0$} {0:#x} {1:.0$}")]
        Width(usize, f32),
        #[message("{0} {0:p}")]
        Pointer(&'static str),
    }

    let message = Message::Strings(String::from("a"), "b", &"c");
    assert_eq!(message.to_string(), "a \"a\" b c");

    let message = Message::Boxed("a".into(), Box::new(1), &'b');
    assert_eq!(message.to_string(), "a 1 b");

    let message = Message::OnlyDebug(Opaque("a"), 1);
    assert_eq!(message.to_string(), "Opaque(\"a\") 1");

    let message = Message::Width(3, 1.5);
    assert_eq!(message.to_string(), "3   3 0x3 1.500");

    let string = "a";
    let expected = format!("a {string:p}");
    assert_eq!(Message::Pointer(string).to_string(), expected);
}

/// The generated code calls a method, which must not be one of the user's.
#[test]
fn display_methods() {
    trait AsDisplay {
        fn as_display(&self) -> &'static str {
            "trait"
        }
    }

    impl<T> AsDisplay for T where T: ?Sized {}

    struct Inherent;

    impl Inherent {
        fn as_display(&self) -> &'static str {
            "inherent"
        }

        fn __as_display(&self) -> &'static str {
            "inherent"
        }
    }

    impl fmt::Display for Inherent {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("display")
        }
    }

    #[derive(because::Message)]
    #[message("{} {} {field}", .0.as_display(), .1.as_display(), field = .0.__as_display())]
    struct Arguments(Inherent, u32);

    #[derive(because::Message)]
    #[message("{0} {1}")]
    struct Fields(Inherent, u32);

    assert_eq!(Fields(Inherent, 1).to_string(), "display 1");

    let message = Arguments(Inherent, 1);
    assert_eq!(message.to_string(), "inherent trait inherent");
}

/// A field can be used wherever an expression starts.
#[test]
fn fields_in_arguments() {
    fn first(values: &[u32]) -> u32 {
        values[0]
    }

    struct Pair(u32, (u32, u32));

    struct Wrapper<'a> {
        inner: &'a [u32],
    }

    #[derive(because::Message)]
    enum Message {
        #[message("{} {} {}", first(.0), first(&.0[1..]), .0.first().unwrap())]
        Calls(Vec<u32>),
        #[message("{} {} {} {}", .0.0, .0.1.0, (.0.1).1, .0 .1 .1)]
        Nested(Pair),
        #[message("{:?} {:?} {:?}", *.0..*.1, ..=*.1, (*.0..).start)]
        Ranges(u32, u32),
        #[message("{} {} {} {}", .0 + .1, *.0 > *.1, -.0 < -.1, !.0 & .1)]
        Operators(i32, i32),
        #[message(
            "{} {} {}",
            if .0.is_empty() { .1 } else { &.0[0] },
            match .1 { 0 => .0.len(), _ => { return Err(fmt::Error) } },
            .0.iter().map(|n| n + .1).sum::<u32>(),
        )]
        Blocks(Vec<u32>, u32),
        #[message("{}", Wrapper { inner: .values }.inner.len())]
        Struct { values: Vec<u32> },
        #[message("{} {}", format!("{:?}", .name), [.name.as_str(), .other].concat())]
        Macro { name: String, other: String },
        #[message("{} {}", Vec::<u32>::new().len(), Option::<fn() -> u32>::None.is_none())]
        Generics,
        #[message("{}", 'outer: { if *.0 > 0 { break 'outer .0 } &0 })]
        Label(u32),
        #[message("{} {}", .0.iter().map(|value| value.len()).max().unwrap(), self.describe())]
        Method(Vec<&'static str>),
    }

    impl Message {
        fn describe(&self) -> &'static str {
            "described"
        }
    }

    assert_eq!(Message::Calls(vec![1, 2]).to_string(), "1 2 1");
    let message = Message::Nested(Pair(1, (2, 3)));
    assert_eq!(message.to_string(), "1 2 3 3");
    assert_eq!(Message::Ranges(1, 2).to_string(), "1..2 ..=2 1");
    assert_eq!(Message::Operators(1, 2).to_string(), "3 false false 2");
    assert_eq!(Message::Blocks(vec![1, 2], 0).to_string(), "1 2 3");

    let values = vec![1, 2];
    assert_eq!(Message::Struct { values }.to_string(), "2");

    let message = Message::Macro {
        name: "a".into(),
        other: "b".into(),
    };
    assert_eq!(message.to_string(), "\"a\" ab");

    assert_eq!(Message::Generics.to_string(), "0 true");
    assert_eq!(Message::Label(1).to_string(), "1");
    let message = Message::Method(vec!["a", "bc"]);
    assert_eq!(message.to_string(), "2 described");
}

/// Both the string and what's in the arguments can be put together by a macro.
#[test]
fn fields_from_macro() {
    macro_rules! message {
        ($name:ident, $string:literal, $field:ident, $index:tt, $literal:literal, $expr:expr) => {
            #[derive(because::Message)]
            enum $name {
                #[message($string, value = .$field, other = .other + $expr)]
                Named { $field: u32, other: u32 },
                #[message("{} {}", .$index, .$literal)]
                Unnamed(u32, u32),
            }
        };
    }

    message!(Message, "{value} {field} {other}", field, 1, 0, 1 + 1);

    let message = Message::Named { field: 1, other: 2 };
    assert_eq!(message.to_string(), "1 1 4");
    assert_eq!(Message::Unnamed(1, 2).to_string(), "2 1");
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
fn alternate() {
    let error = "x".parse::<u32>().context(Message::Unit).unwrap_err();
    assert_eq!(format!("{error:#}"), "Unit: invalid digit found in string");
    assert_eq!(format!("{error}"), "Unit");

    let error = fail(Opaque("a")).context(Message::Unit).unwrap_err();
    assert_eq!(format!("{error:#}"), "Unit: Opaque(\"a\")");

    let error = fail(String::from("text"))
        .context(Message::Unit)
        .unwrap_err();
    assert_eq!(format!("{error:#}"), "Unit: text");

    let error = Error::from(Message::Unit);
    assert_eq!(format!("{error:#}"), "Unit");
}

#[test]
#[cfg(feature = "alloc")]
fn alternate_nested() {
    let error = "x".parse::<u32>().context(Message::Tuple("a", 1));
    let error = error.context(Message::Unit);
    let error = error.context(Message::Escaped).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "{escaped}: Unit: Tuple \"a\" 1: invalid digit found in string"
    );
    assert_eq!(format!("{error}"), "{escaped}");
}

/// Only `{:#}` changes how the message and the causes are formatted.
#[test]
fn alternate_with_custom_display() {
    struct Custom(&'static str);

    impl fmt::Display for Custom {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            if f.alternate() {
                f.write_str("alternate ")?;
            }

            f.pad(self.0)
        }
    }

    #[derive(because::Error)]
    struct Error {
        message: Custom,
        source: Option<Source>,
    }

    #[derive(because::Source)]
    enum Source {
        #[source(display)]
        Custom(Custom),
    }

    impl fmt::Debug for Source {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("Source")
        }
    }

    let error = fail(Custom("cause")).context(Custom("message"));
    let error = error.unwrap_err();
    assert_eq!(format!("{error:#}"), "message: cause");
    assert_eq!(format!("{error}"), "message");
    assert_eq!(format!("{error:>9}|{error:.4}"), "  message|mess");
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
    assert_eq!(format!("{error:?}"), "It's a \"quote\"\n");
    assert_eq!(
        format!("{error:#?}"),
        lines(&[
            "Error {",
            "    message: \"It's a \\\"quote\\\"\\n\",",
            "    source: None,",
            "}",
        ])
    );

    let error = fail(Opaque("a")).context(Message::Unit).unwrap_err();
    assert_eq!(
        format!("{error:?}"),
        lines(&["Unit", "", "Caused by:", "    Opaque(\"a\")"])
    );
    assert_eq!(
        format!("{error:#?}"),
        lines(&[
            "Error {",
            "    message: \"Unit\",",
            "    source: Some(",
            "        Opaque(",
            "            Opaque(",
            "                \"a\",",
            "            ),",
            "        ),",
            "    ),",
            "}",
        ])
    );
}

/// `{:?}` reports the message as written, then its causes, like `anyhow`.
mod report {
    use super::*;

    #[derive(because::Error)]
    struct Error {
        message: Message,
        #[cfg(feature = "alloc")]
        source: Option<Box<Source>>,
        #[cfg(not(feature = "alloc"))]
        source: Option<Source>,
    }

    #[derive(because::Message)]
    enum Message {
        #[message("Line one\nline two")]
        Lines,
        #[cfg(feature = "alloc")]
        #[message("Outer")]
        Outer,
    }

    #[derive(Debug, because::Source)]
    enum Source {
        #[source(display)]
        Text(&'static str),
        #[cfg(feature = "alloc")]
        Nested(Error),
    }

    #[test]
    fn no_source() {
        let error = Error::from(Message::Lines);
        assert_eq!(format!("{error:?}"), "Line one\nline two");
        assert_eq!(
            format!("{error:#?}"),
            lines(&[
                "Error {",
                "    message: \"Line one\\nline two\",",
                "    source: None,",
                "}",
            ])
        );
    }

    #[test]
    fn one_cause() {
        let error = fail("Cause one\ncause two")
            .context(Message::Lines)
            .unwrap_err();
        assert_eq!(
            format!("{error:?}"),
            lines(&[
                "Line one",
                "line two",
                "",
                "Caused by:",
                "    Cause one",
                "    cause two",
            ])
        );
        assert_eq!(
            format!("{error:#?}"),
            lines(&[
                "Error {",
                "    message: \"Line one\\nline two\",",
                "    source: Some(",
                "        Text(",
                "            \"Cause one\\ncause two\",",
                "        ),",
                "    ),",
                "}",
            ])
        );
    }

    #[test]
    #[cfg(feature = "alloc")]
    fn nested() {
        let error = fail("Cause one\ncause two");
        let error = error.context(Message::Lines);
        let error = error.context(Message::Outer).unwrap_err();
        assert_eq!(
            format!("{error:?}"),
            lines(&[
                "Outer",
                "",
                "Caused by:",
                "    0: Line one",
                "       line two",
                "    1: Cause one",
                "       cause two",
            ])
        );
        assert_eq!(
            format!("{error:#?}"),
            lines(&[
                "Error {",
                "    message: \"Outer\",",
                "    source: Some(",
                "        Nested(",
                "            Error {",
                "                message: \"Line one\\nline two\",",
                "                source: Some(",
                "                    Text(",
                "                        \"Cause one\\ncause two\",",
                "                    ),",
                "                ),",
                "            },",
                "        ),",
                "    ),",
                "}",
            ])
        );
    }

    /// Every line of a cause is indented, even an empty one.
    #[test]
    fn empty_lines() {
        let error = fail("\n").context(Message::Lines).unwrap_err();
        assert_eq!(
            format!("{error:?}"),
            lines(&["Line one", "line two", "", "Caused by:", "    ", "    "])
        );
    }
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
    #[message("Failed {0}")]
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
        format!("{error:#?}"),
        lines(&[
            "Failure {",
            "    what: \"Failed 1\",",
            "    why: Some(",
            "        Fmt(",
            "            Error,",
            "        ),",
            "    ),",
            "    source: 0,",
            "}",
        ])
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
        format!("{error:#?}"),
        lines(&[
            "Error {",
            "    message: \"Failed\",",
            "    source: Some(",
            "        Fmt(",
            "            Error,",
            "        ),",
            "    ),",
            "    old: Old,",
            "}",
        ])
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

    #[allow(non_upper_case_globals)]
    const __field: u32 = 5;

    #[derive(because::Message)]
    enum __E_ {
        #[message("{__f} {f} {}", .__f + .f)]
        Named { __f: u32, f: u32 },
        #[message("{__field1} {__field0} {x} {f}", x = .__field1 - .__field0, f = __field)]
        Bindings { __field1: u32, __field0: u32 },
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

    let message = __E_::Bindings {
        __field1: 3,
        __field0: 1,
    };
    assert_eq!(message.to_string(), "3 1 2 5");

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
                #[message("Inner {__f} {_f}", _f = .__f + 1)]
                Inner { __f: u32 },
                #[message("Tuple {0} {next}", next = .0 + 1)]
                Tuple(u32),
                #[message($($format)*)]
                Outer { $field: u32 },
            }
        };
    }

    message!(Message, f, "Outer {f} {}", .f + 1);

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
        "Outer {line} {}", .line + 1
    );

    let error = fail(fmt::Error)
        .context(What::Inner { path: 1 })
        .unwrap_err();
    assert_eq!(error.to_string(), "Inner 1");
    assert!(error.source().unwrap().is::<fmt::Error>());
    assert_eq!(error.count, 0);
    assert_eq!(
        format!("{error:#?}"),
        lines(&[
            "Failure {",
            "    what: \"Inner 1\",",
            "    cause: Some(",
            "        Fmt(",
            "            Error,",
            "        ),",
            "    ),",
            "    count: 0,",
            "}",
        ])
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
    assert_eq!(format!("{error:#}"), "Failed");
    assert!(error.source().is_none());
    assert_eq!(
        format!("{error:#?}"),
        lines(&["Error {", "    message: \"Failed\",", "}",])
    );

    let error = Error::from(Message);
    assert_eq!(error.message.to_string(), "Failed");
}

/// None of this needs a feature, since the box is never named by because.
mod boxed_message {
    use super::*;

    // Private, even though one of the errors isn't.
    #[derive(because::Message)]
    enum Message {
        #[message("Missing")]
        Missing,
        #[message("Copying {from} to {to}")]
        Copying { from: String, to: String },
        #[message("It's a \"quote\"")]
        Quote,
    }

    #[derive(Debug, because::Source)]
    enum Source {
        Fmt(fmt::Error),
        Nested(Box<Error>),
    }

    #[derive(because::Error)]
    pub struct Error {
        #[error(boxed)]
        message: Box<Message>,
        source: Option<Source>,
    }

    fn copying() -> Message {
        Message::Copying {
            from: String::from("a"),
            to: String::from("b"),
        }
    }

    #[test]
    fn context() {
        let error = fail(fmt::Error).context(copying()).unwrap_err();
        assert!(matches!(*error.message, Message::Copying { .. }));
        assert_eq!(error.to_string(), "Copying a to b");
        assert!(error.source().unwrap().is::<fmt::Error>());

        let error = fail(fmt::Error).with_context(copying).unwrap_err();
        assert_eq!(error.to_string(), "Copying a to b");
        assert!(error.source().unwrap().is::<fmt::Error>());
    }

    #[test]
    fn option() {
        let error = None::<u32>.context(Message::Missing).unwrap_err();
        assert_eq!(error.to_string(), "Missing");
        assert!(error.source().is_none());

        let error = None::<u32>.with_context(copying).unwrap_err();
        assert_eq!(error.to_string(), "Copying a to b");
    }

    #[test]
    fn convert() {
        fn check() -> Result<(), Error> {
            Err(Message::Missing)?
        }

        assert_eq!(check().unwrap_err().to_string(), "Missing");
        assert_eq!(Error::from(copying()).to_string(), "Copying a to b");
    }

    #[test]
    fn format() {
        let error = fail(fmt::Error).context(Message::Quote).unwrap_err();
        let error = fail(Box::new(error)).context(copying()).unwrap_err();
        assert_eq!(format!("{error}"), "Copying a to b");
        assert_eq!(
            format!("{error:#}"),
            format!("Copying a to b: It's a \"quote\": {}", fmt::Error)
        );

        let error = Error::from(Message::Quote);
        assert_eq!(
            format!("{error:#?}"),
            lines(&[
                "Error {",
                "    message: \"It's a \\\"quote\\\"\",",
                "    source: None,",
                "}",
            ])
        );
    }

    #[test]
    fn size() {
        #[derive(because::Error)]
        struct Error {
            #[error(boxed)]
            message: Box<Message>,
        }

        #[derive(because::Message)]
        #[message("Copying {0} to {1}")]
        struct Message(String, String);

        assert_eq!(size_of::<Error>(), size_of::<usize>());
        assert!(size_of::<Error>() < size_of::<Message>());

        let error = Error::from(Message(String::from("a"), String::from("b")));
        assert_eq!(error.to_string(), "Copying a to b");
        assert!(error.source().is_none());
    }

    /// The message is named by implementations for it, and private everywhere.
    #[test]
    fn visibility() {
        macro_rules! declare {
            ($name:ident, $($vis:tt)*) => {
                mod $name {
                    pub(super) mod nested {
                        #[derive(because::Error)]
                        $($vis)* struct Error {
                            #[error(boxed)]
                            message: Box<Message>,
                            source: Option<Source>,
                        }

                        #[derive(because::Message)]
                        #[message("Failed")]
                        struct Message;

                        #[derive(Debug, because::Source)]
                        enum Source {
                            Fmt(std::fmt::Error),
                        }

                        pub fn check() {
                            use because::Context;

                            let error = Err::<(), _>(std::fmt::Error).context(Message);
                            let error: Error = error.unwrap_err();
                            assert_eq!(error.to_string(), "Failed");
                            assert!(std::error::Error::source(&error).is_some());
                        }
                    }
                }

                $name::nested::check();
            };
        }

        declare!(private,);
        declare!(in_super, pub(super));
        declare!(in_crate, pub(crate));
        declare!(public, pub);
    }

    #[test]
    fn custom_display() {
        struct Custom(&'static str);

        impl fmt::Display for Custom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.0)
            }
        }

        #[derive(because::Error)]
        struct Error {
            #[error(boxed)]
            message: Box<Custom>,
        }

        let error = None::<u32>.context(Custom("Failed")).unwrap_err();
        assert_eq!(error.to_string(), "Failed");
        assert_eq!(
            format!("{error:#?}"),
            lines(&["Error {", "    message: \"Failed\",", "}",])
        );
    }

    #[test]
    fn marked_field() {
        #[derive(because::Error)]
        struct Error {
            // Isn't the message.
            message: u32,
            #[message]
            #[error(boxed)]
            what: std::boxed::Box<What>,
            #[source]
            why: Option<Why>,
        }

        #[derive(because::Message)]
        #[message("Failed {0}")]
        struct What(u32);

        #[derive(Debug, because::Source)]
        enum Why {
            Fmt(fmt::Error),
        }

        let error = fail(fmt::Error).context(What(1)).unwrap_err();
        assert_eq!(error.what.0, 1);
        assert_eq!(error.message, 0);
        assert_eq!(error.to_string(), "Failed 1");
        assert!(error.source().unwrap().is::<fmt::Error>());
    }

    /// The box can have another name, as long as the message is written out.
    #[test]
    fn alias() {
        type Alias<T> = Box<T>;

        #[derive(because::Error)]
        struct Error {
            #[error(boxed)]
            message: Alias<Message>,
        }

        #[derive(because::Message)]
        #[message("Failed")]
        struct Message;

        let error = None::<u32>.context(Message).unwrap_err();
        assert_eq!(error.to_string(), "Failed");
    }

    #[test]
    fn types_from_macro() {
        macro_rules! declare {
            ($error:ident, $field:ty) => {
                #[derive(because::Error)]
                struct $error {
                    #[error(boxed)]
                    message: $field,
                }
            };
            ($error:ident, box $message:ty) => {
                #[derive(because::Error)]
                struct $error {
                    #[error(boxed)]
                    message: Box<$message>,
                }
            };
        }

        declare!(First, Box<FirstMessage>);
        declare!(Second, box SecondMessage);

        #[derive(because::Message)]
        #[message("First")]
        struct FirstMessage;

        #[derive(because::Message)]
        #[message("Second")]
        struct SecondMessage;

        assert_eq!(First::from(FirstMessage).to_string(), "First");
        assert_eq!(Second::from(SecondMessage).to_string(), "Second");
    }

    /// A box is never a message, so a trait object has to be in one.
    #[test]
    #[cfg(feature = "alloc")]
    fn trait_object() {
        #[derive(because::Error)]
        struct Error {
            message: Message,
        }

        #[derive(because::Message)]
        #[message("Failed {0}")]
        struct Message(Box<dyn fmt::Display>);

        let error = None::<u32>.context(Message(Box::new(1))).unwrap_err();
        assert_eq!(error.to_string(), "Failed 1");
    }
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

#[test]
fn qualified_source_types() {
    trait Device {
        type Error;
    }

    struct Disk;

    impl Device for Disk {
        type Error = fmt::Error;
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
        // Resolved by an `impl` in this crate, so it can be converted.
        Disk(<Disk as Device>::Error),
        // Resolved by an `impl` in `core`, so `From` would conflict.
        #[source(no_from)]
        Parse(<u8 as core::str::FromStr>::Err),
    }

    let error = fail(fmt::Error).context(Message).unwrap_err();
    assert!(matches!(error.source, Some(Source::Disk(..))));
    assert!(error.source().unwrap().is::<fmt::Error>());

    let error = "x"
        .parse::<u8>()
        .map_err(Source::Parse)
        .context(Message)
        .unwrap_err();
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
        #[message("{type:>3} {} {move}", .r#type + .type, r#move = .r#type)]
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
        format!("{error:#?}"),
        lines(&[
            "Error {",
            "    type: \"1\",",
            "    move: Some(",
            "        Fmt(",
            "            Error,",
            "        ),",
            "    ),",
            "    fn: 0,",
            "}",
        ])
    );

    let message = Message::Arguments { r#type: 1 };
    assert_eq!(message.to_string(), "  1 2 1");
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
        format!("{error:#?}"),
        lines(&[
            "Error {",
            "    message: \"Failed\",",
            "    source: Some(",
            "        Fmt(",
            "            Error,",
            "        ),",
            "    ),",
            "}",
        ])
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
        #[message("Disabled {0}")]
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

#[test]
#[cfg(feature = "alloc")]
fn boxed_trait_objects() {
    use std::error::Error as StdError;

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
        Plain(Box<dyn StdError>),
        Send(Box<dyn StdError + Send>),
        SendSync(Box<dyn StdError + Send + Sync>),
    }

    fn inner() -> Error {
        "x".parse::<u32>().context(Message::Unit).unwrap_err()
    }

    fn check(error: Outer) {
        assert_eq!(
            format!("{error:#}"),
            "Outer: Unit: invalid digit found in string"
        );

        let source = error.source().unwrap();
        assert_eq!(
            source.downcast_ref::<Error>().unwrap().message,
            Message::Unit
        );
        assert!(source.source().unwrap().is::<ParseIntError>());
    }

    check(
        fail(Box::new(inner()) as Box<dyn StdError>)
            .context(OuterMessage)
            .unwrap_err(),
    );
    check(
        fail(Box::new(inner()) as Box<dyn StdError + Send>)
            .context(OuterMessage)
            .unwrap_err(),
    );

    fn question_mark() -> Result<(), Outer> {
        let result: Result<(), Box<dyn StdError + Send + Sync>> = Err(inner().into());
        result.context(OuterMessage)?;
        Ok(())
    }

    let error = question_mark().unwrap_err();
    assert!(matches!(error.source, Some(OuterSource::SendSync(..))));
    check(error);
}

#[test]
#[cfg(feature = "alloc")]
fn deref_to_trait_object() {
    use std::error::Error as StdError;
    use std::ops::Deref;

    /// Like `anyhow::Error`: dereferences to an error, but isn't one itself.
    #[derive(Debug)]
    struct Report(Box<dyn StdError + Send + Sync>);

    impl Deref for Report {
        type Target = dyn StdError + Send + Sync + 'static;

        fn deref(&self) -> &Self::Target {
            &*self.0
        }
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
        #[source(deref)]
        Report(Report),
        #[source(deref, no_from)]
        Boxed(Box<dyn StdError>),
    }

    fn inner() -> Error {
        "x".parse::<u32>().context(Message::Unit).unwrap_err()
    }

    let error = fail(Report(Box::new(inner())))
        .context(OuterMessage)
        .unwrap_err();

    assert!(matches!(error.source, Some(OuterSource::Report(..))));
    assert_eq!(error.to_string(), "Outer");
    assert_eq!(
        format!("{error:#}"),
        "Outer: Unit: invalid digit found in string"
    );

    let source = error.source().unwrap();
    assert_eq!(
        source.downcast_ref::<Error>().unwrap().message,
        Message::Unit
    );
    let cause = source.source().unwrap();
    assert!(cause.is::<ParseIntError>());
    assert!(cause.source().is_none());

    let error = fail(OuterSource::Boxed(Box::new(inner())))
        .context(OuterMessage)
        .unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "Outer: Unit: invalid digit found in string"
    );
}

/// Errors with a message of their own, which have no source.
mod leaf {
    use std::error::Error as _;

    use because::Context;

    use super::{fail, lines};

    #[derive(Clone, PartialEq, because::Error)]
    #[non_exhaustive]
    enum Invalid {
        /// Documented, like any other variant.
        #[message("Must be at least {min} characters.")]
        PasswordTooShort { min: usize },
        #[message("An email is required.")]
        EmailRequired,
        #[message("{0} is already taken")]
        Conflict(&'static str),
        #[message("Expected {0} to {1}, but got {2:?}")]
        Range(u32, u32, Option<u32>),
        #[message("Line one\nline two")]
        Lines,
    }

    #[derive(because::Error)]
    #[message("Timed out after {seconds}s")]
    struct TimedOut {
        seconds: u64,
    }

    #[derive(because::Error)]
    #[message("Closed")]
    struct Closed;

    #[derive(because::Error)]
    #[message("Retrying {0} ({1} left)")]
    struct Retrying(&'static str, u32);

    #[derive(because::Error)]
    enum Never {}

    #[derive(because::Error)]
    struct Error {
        message: Message,
        source: Option<Source>,
    }

    #[derive(because::Message)]
    #[message("Signing up")]
    struct Message;

    #[derive(Debug, because::Source)]
    enum Source {
        Invalid(Invalid),
        TimedOut(TimedOut),
    }

    #[test]
    fn display() {
        let error = Invalid::PasswordTooShort { min: 8 };
        assert_eq!(error.to_string(), "Must be at least 8 characters.");
        assert_eq!(format!("{error:#}"), "Must be at least 8 characters.");
        assert_eq!(Invalid::EmailRequired.to_string(), "An email is required.");
        assert_eq!(Invalid::Conflict("bob").to_string(), "bob is already taken");

        let error = Invalid::Range(1, 4, Some(5));
        assert_eq!(error.to_string(), "Expected 1 to 4, but got Some(5)");

        assert_eq!(TimedOut { seconds: 3 }.to_string(), "Timed out after 3s");
        assert_eq!(Closed.to_string(), "Closed");
        assert_eq!(Retrying("a", 2).to_string(), "Retrying a (2 left)");
    }

    #[test]
    fn debug() {
        let error = Invalid::PasswordTooShort { min: 8 };
        assert_eq!(format!("{error:?}"), "Must be at least 8 characters.");
        assert_eq!(format!("{:?}", Invalid::Lines), "Line one\nline two");
        assert_eq!(format!("{Closed:?}"), "Closed");

        assert_eq!(
            format!("{error:#?}"),
            lines(&["PasswordTooShort {", "    min: 8,", "}"])
        );

        assert_eq!(format!("{:#?}", Invalid::EmailRequired), "EmailRequired");

        assert_eq!(
            format!("{:#?}", Invalid::Conflict("bob")),
            lines(&["Conflict(", "    \"bob\",", ")"])
        );

        assert_eq!(
            format!("{:#?}", Invalid::Range(1, 4, None)),
            lines(&["Range(", "    1,", "    4,", "    None,", ")"])
        );

        assert_eq!(
            format!("{:#?}", TimedOut { seconds: 3 }),
            lines(&["TimedOut {", "    seconds: 3,", "}"])
        );

        assert_eq!(format!("{Closed:#?}"), "Closed");

        assert_eq!(
            format!("{:#?}", Retrying("a", 2)),
            lines(&["Retrying(", "    \"a\",", "    2,", ")"])
        );
    }

    #[test]
    fn no_source() {
        assert!(Invalid::EmailRequired.source().is_none());
        assert!(TimedOut { seconds: 3 }.source().is_none());
        assert!(Closed.source().is_none());

        fn check<T: std::error::Error + Send + Sync + 'static>() {}
        check::<Invalid>();
        check::<Never>();
    }

    #[test]
    fn matched() {
        fn validate(password: &str) -> Result<(), Invalid> {
            if password.len() < 8 {
                return Err(Invalid::PasswordTooShort { min: 8 });
            }

            Ok(())
        }

        assert!(validate("long enough").is_ok());

        let error = validate("short").unwrap_err();
        assert!(matches!(error, Invalid::PasswordTooShort { min: 8 }));
        assert!(error == Invalid::PasswordTooShort { min: 8 });
    }

    #[test]
    fn as_source() {
        let error = fail(Invalid::Conflict("bob")).context(Message).unwrap_err();
        assert!(matches!(
            error.source,
            Some(Source::Invalid(Invalid::Conflict("bob")))
        ));

        let source = error.source().unwrap();
        assert_eq!(
            source.downcast_ref::<Invalid>(),
            Some(&Invalid::Conflict("bob"))
        );
        assert!(source.source().is_none());

        assert_eq!(format!("{error:#}"), "Signing up: bob is already taken");

        assert_eq!(
            format!("{error:?}"),
            lines(&["Signing up", "", "Caused by:", "    bob is already taken"])
        );

        let error = fail(TimedOut { seconds: 3 }).context(Message).unwrap_err();
        assert_eq!(format!("{error:#}"), "Signing up: Timed out after 3s");

        assert_eq!(
            format!("{error:#?}"),
            lines(&[
                "Error {",
                "    message: \"Signing up\",",
                "    source: Some(",
                "        TimedOut(",
                "            TimedOut {",
                "                seconds: 3,",
                "            },",
                "        ),",
                "    ),",
                "}",
            ])
        );
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn boxed() {
        let error: Box<dyn std::error::Error> = Box::new(Invalid::EmailRequired);
        assert_eq!(error.to_string(), "An email is required.");
        assert!(error.is::<Invalid>());
    }
}
