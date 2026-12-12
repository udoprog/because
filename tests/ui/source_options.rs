use std::fmt::Error;

#[derive(Debug, because::Source)]
enum Source {
    #[source]
    Bare(Error),
    #[source()]
    Empty(Error),
    #[source = "debug"]
    Value(Error),
    #[source[debug]]
    Brackets(Error),
    #[source { debug }]
    Braces(Error),
    #[source(debug, debug)]
    Debug(Error),
    #[source(no_from, display, display, no_from)]
    Display(Error),
    #[source(no_from)]
    #[source(no_from)]
    Attributes(Error),
    #[source(display, debug)]
    Both(u32),
    #[source(debug = true, no_from(Error), "display", std::debug, debug display)]
    Invalid(Error),
    #[source(,)]
    Comma(Error),
    #[source(debug,, no_from)]
    Commas(Error),
    #[r#source(debug(a, b))]
    Raw(Error),
}

fn main() {}
