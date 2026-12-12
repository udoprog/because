use wasm_bindgen_futures::{JsFuture, spawn_local};
use yew::prelude::*;

use sockel::{Button, ButtonVariant, Cluster, Gap, Stack, TabItem, Tabs};

use crate::{CRATES_IO, DOCS_RS, class};

const CARGO_ADD: &str = "cargo add because";
const CARGO_TOML: &str = r#"because = "0.1""#;
const CARGO_NO_STD: &str = r#"because = { version = "0.1", default-features = false }"#;

/// Colours are custom properties, which `style/_index.scss` sets.
const HERO_ART: &str = include_str!("../art/hero.svg");

struct Demo {
    tab: &'static str,
    title: &'static str,
    about: &'static str,
    code: &'static str,
    chapter: (&'static str, &'static str),
}

const DEMOS: &[Demo] = &[
    Demo {
        tab: "Context",
        title: "Attach what you were doing",
        about: "Call .context(...) on any Result or Option. A failing Result wraps its error in Source; a None becomes an Error with no source.",
        code: r#"use std::path::Path;
use because::Context;

fn read_port(path: &Path) -> Result<u16, Error> {
    let config = std::fs::read_to_string(path)
        .with_context(|| Message::Reading { path: path.to_owned() })?;
    let port = config
        .trim()
        .strip_prefix("port=")
        .context(Message::MissingPort)?;
    port.parse()
        .with_context(|| Message::ParsingPort(port.to_owned()))
}

// => Reading config.toml
//    caused by: No such file or directory"#,
        chapter: ("getting-started", "Getting started"),
    },
    Demo {
        tab: "Chaining",
        title: "Errors can reference themselves",
        about: "Include Error inside Source (with a boxed source field) so higher-level calls can wrap lower-level Results with .context(...), building static multi-layer chains like anyhow.",
        code: r#"#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

#[derive(Debug, because::Source)]
enum Source {
    Io(std::io::Error),
    Nested(Error),
}

fn load_app(path: &Path) -> Result<App, Error> {
    let port = read_port(path).context(Message::LoadingApp)?;
    Ok(App { port })
}

// => Loading app
//    caused by: Reading config.toml
//    caused by: No such file or directory"#,
        chapter: ("sources#nested-errors", "Declaring sources"),
    },
    Demo {
        tab: "No source",
        title: "Errors without a cause",
        about: "Not every failure wraps another error. Omit the source field, or convert a Message directly into Error with From or ?.",
        code: r#"#[derive(because::Error)]
struct Error {
    message: Message,
}

#[derive(because::Message)]
enum Message {
    #[message("Expected {expected} bytes, got {actual}")]
    BadLength { expected: usize, actual: usize },
}

fn check(bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() != 4 {
        Err(Message::BadLength { expected: 4, actual: bytes.len() })?;
    }
    Ok(())
}

// => Expected 4 bytes, got 3"#,
        chapter: ("errors#storing-the-source", "The Error struct"),
    },
    Demo {
        tab: "Paths",
        title: "Format paths without .display()",
        about: "With the default std feature, Path, PathBuf, Cow<Path> and smart pointers to them display straight in #[message(\"...\")].",
        code: r#"use std::path::{Path, PathBuf};

#[derive(because::Message)]
enum Message {
    #[message("Reading {0}")]
    Reading(PathBuf),
    #[message("Writing {path}")]
    Writing { path: &'static Path },
    #[message("Sending {len} bytes to {0}", len = .1.len())]
    Sending(&'static str, Vec<u8>),
}

// => Reading /etc/app.toml
// => Sending 128 bytes to server"#,
        chapter: ("messages#paths-in-messages", "Writing messages"),
    },
    Demo {
        tab: "Any cause",
        title: "Wrap types that aren't Error",
        about: "When a library returns an error code, a String, or a JsValue, mark the variant with #[source(debug)] or #[source(display)].",
        code: r#"#[derive(Debug)]
struct Code(u32);

#[derive(Debug, because::Source)]
enum Source {
    #[source(debug)]
    Code(Code),
    #[source(display)]
    Text(String),
    #[source(display, no_from)]
    OtherText(String),
}

let err = Err::<(), _>(Code(42))
    .context(Message::Calling)
    .unwrap_err();

// => Calling device
//    caused by: Code(42)"#,
        chapter: (
            "sources#types-that-dont-implement-error",
            "Declaring sources",
        ),
    },
    Demo {
        tab: "Private",
        title: "Keep internals out of your API",
        about: "Make Error public while Message and Source stay private. Add inherent methods for the few checks callers actually need.",
        code: r#"#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
}

impl Error {
    pub fn is_not_found(&self) -> bool {
        matches!(
            self.source.as_deref(),
            Some(Source::Io(e)) if e.kind() == std::io::ErrorKind::NotFound
        )
    }
}

// Callers only ever see `Error`."#,
        chapter: (
            "errors#your-own-methods-and-conversions",
            "The Error struct",
        ),
    },
    Demo {
        tab: "no_std",
        title: "Runs without std or alloc",
        about: "Turn off default features to use because in bare no_std crates. Store the source inline with Option<Source>.",
        code: r#"#![no_std]

use core::str::Utf8Error;
use because::Context;

#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Source>,
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("Decoding header")]
    DecodingHeader,
}

#[derive(Debug, because::Source)]
enum Source {
    Utf8(Utf8Error),
}"#,
        chapter: ("no-std", "Features and no_std"),
    },
];

const BEFORE_CODE: &str = r#"#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("Reading config {path}")]
    ReadConfig { path: PathBuf, source: io::Error },
    #[error("Reading lock {path}")]
    ReadLock { path: PathBuf, source: io::Error },
    #[error("Writing cache {path}")]
    WriteCache { path: PathBuf, source: io::Error },
}

// At every call site:
fs::read_to_string(&path)
    .map_err(|source| Error::ReadConfig { path, source })?;"#;

const AFTER_CODE: &str = r#"#[derive(because::Message)]
enum Message {
    #[message("Reading config {0}")]
    ReadConfig(PathBuf),
    #[message("Reading lock {0}")]
    ReadLock(PathBuf),
    #[message("Writing cache {0}")]
    WriteCache(PathBuf),
}

#[derive(Debug, because::Source)]
enum Source { Io(io::Error) }

// At every call site:
fs::read_to_string(&path)
    .with_context(|| Message::ReadConfig(path))?;"#;

const PARTS: &[(&str, &str)] = &[
    (
        "#[derive(because::Error)]",
        "Generates Display, Debug, core::error::Error, From<Message>, and wires your Message to Context.",
    ),
    (
        "#[derive(because::Message)]",
        "Generates Display from #[message(\"...\")] format strings, with direct field placeholders and Path formatting.",
    ),
    (
        "#[derive(because::Source)]",
        "Generates From<T> for each cause and dispatches Error::source(), including #[source(debug)] and #[source(display)].",
    ),
    (
        "because::Context",
        "Adds .context(msg) and .with_context(|| msg) to both Result<T, E> and Option<T>.",
    ),
];

const HIGHLIGHTS: &[(&str, &str)] = &[
    (
        "Any message, any source",
        "Opening, reading and parsing a file can all share the same Message or the same Source without cross-product variants.",
    ),
    (
        "Small on the stack",
        "Use source: Option<Box<Source>> with alloc so Result<T, Error> stays compact, or Option<Source> in bare no_std.",
    ),
    (
        "Paths just display",
        "Under the default std feature, PathBuf, &Path, Cow<Path>, Box, Rc and Arc fields format cleanly without .display().",
    ),
    (
        "Not only core::error::Error",
        "Error codes, strings and opaque Debug types work as sources through zero-allocation transparent adapters.",
    ),
    (
        "Your own struct, your own methods",
        "Add extra fields (initialized via Default), inherent inspection methods, or custom From conversions directly on Error.",
    ),
    (
        "Self-referencing chains",
        "Include Error itself inside Source (boxed) so higher-level functions can layer .context(...) over lower-level Results, mimicking anyhow statically.",
    ),
];

#[derive(Properties, PartialEq)]
struct CommandProps {
    text: AttrValue,
}

/// A command or Cargo.toml snippet with a copy button.
#[function_component]
fn Command(props: &CommandProps) -> Html {
    let label = use_state(|| "Copy");

    let onclick = {
        let label = label.clone();
        let text = props.text.clone();

        Callback::from(move |_: MouseEvent| {
            let Some(window) = web_sys::window() else {
                return;
            };

            let promise = window.navigator().clipboard().write_text(&text);
            let label = label.clone();

            spawn_local(async move {
                match JsFuture::from(promise).await {
                    Ok(_) => label.set("Copied"),
                    Err(_) => label.set("Press Ctrl+C"),
                }
            });
        })
    };

    html! {
        <div class={class::COMMAND}>
            <code class={class::COMMAND_TEXT}>{ props.text.clone() }</code>
            <button type="button" class={class::COMMAND_COPY} {onclick} aria-live="polite">
                { *label }
            </button>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct CodeBlockProps {
    text: &'static str,
}

/// A code block with light visual styling for comments, attributes and output lines.
#[function_component]
fn CodeBlock(props: &CodeBlockProps) -> Html {
    let line = |line: &'static str| {
        let trimmed = line.trim_start();
        if trimmed.starts_with("// =>") || trimmed.starts_with("//    caused by:") {
            html! { <><span class={class::OUTPUT}>{ line }</span>{ "\n" }</> }
        } else if trimmed.starts_with("//") {
            html! { <><span class={class::COMMENT}>{ line }</span>{ "\n" }</> }
        } else if trimmed.starts_with("#[") || trimmed.starts_with("#![") {
            html! { <><span class={class::ATTR}>{ line }</span>{ "\n" }</> }
        } else {
            html! { <>{ line }{ "\n" }</> }
        }
    };

    html! {
        <pre class={class::CODE} tabindex="0">{ for props.text.lines().map(line) }</pre>
    }
}

#[function_component]
fn Demos() -> Html {
    let selected = use_state(|| AttrValue::from(DEMOS[0].tab));

    let demo = DEMOS
        .iter()
        .find(|demo| demo.tab == selected.as_str())
        .unwrap_or(&DEMOS[0]);

    let on_change = {
        let selected = selected.clone();
        Callback::from(move |value| selected.set(value))
    };

    let tabs = DEMOS
        .iter()
        .map(|demo| TabItem::new(demo.tab, demo.tab))
        .collect::<Vec<_>>();

    html! {
        <div class={class::DEMO}>
            <Tabs {tabs} value={(*selected).clone()} {on_change} label="What because does"
                class={class::DEMO_TABS} />
            <div class={class::DEMO_BODY}>
                <div class={class::DEMO_ABOUT}>
                    <h3>{ demo.title }</h3>
                    <p>{ demo.about }</p>
                    <a href={format!("#/manual/{}", demo.chapter.0)}>{ demo.chapter.1 }</a>
                </div>
                <CodeBlock text={demo.code} />
            </div>
        </div>
    }
}

#[function_component]
pub fn Home() -> Html {
    html! {
        <main>
            <section class={class::HERO}>
                <div class={class::HERO_INNER}>
                    <div class={class::PITCH}>
                        <h1>{ "Errors that know what failed, and why" }</h1>
                        <p>
                            { "Keep what you were doing separate from what went wrong underneath. \
                               Declare each operation once, each cause once, and attach context \
                               right where a call can fail." }
                        </p>
                        <Command text={CARGO_ADD} />
                        <Cluster>
                            <Button variant={ButtonVariant::Primary} href="#tour">{ "See how it works" }</Button>
                            <Button variant={ButtonVariant::Ghost} href="#/manual/">{ "Read the manual" }</Button>
                        </Cluster>
                        <small>{ "Rust 1.85+. Works in no_std. MIT or Apache-2.0." }</small>
                    </div>
                    <div class={class::DIAGRAM}>
                        { Html::from_html_unchecked(AttrValue::Static(HERO_ART)) }
                    </div>
                </div>
            </section>

            <section class={class::SECTION} id="tour">
                <h2>{ "Three small types, and .context() everywhere" }</h2>
                <Demos />
            </section>

            <section class={class::SECTION}>
                <h2>{ "Stop repeating source: io::Error on every variant" }</h2>
                <div class={class::COMPARE}>
                    <div>
                        <h3>{ "When message and cause live together" }</h3>
                        <CodeBlock text={BEFORE_CODE} />
                        <p>
                            { "Every variant that can fail with I/O repeats the source field, \
                               and every call site has to map the error by hand." }
                        </p>
                    </div>
                    <div>
                        <h3>{ "With because" }</h3>
                        <CodeBlock text={AFTER_CODE} />
                        <p>
                            { "Messages name the operation, Source lists each cause once, \
                               and PathBuf formats without .display()." }
                        </p>
                    </div>
                </div>
            </section>

            <section class={class::SECTION}>
                <h2>{ "Three types, each with one job" }</h2>
                <div class={class::ANATOMY}>
                    <div>
                        <p>
                            { "In applications, anyhow is the right choice as a dynamic container for \
                               any error chain. because mimics that pattern statically for libraries: \
                               decoupled Message and Source types let you declare your error chain up \
                               front behind a concrete Error struct." }
                        </p>
                        <p>
                            { "Make Error public and keep Message and Source private to your crate. \
                               You can add messages, swap dependencies, or refactor internals without \
                               a breaking change." }
                        </p>
                        <a href="#/manual/why-because">{ "Why because?" }</a>
                    </div>
                    <dl class={class::PARTS}>
                        { for PARTS.iter().map(|(what, desc)| html! {
                            <div><dt>{ *what }</dt><dd>{ *desc }</dd></div>
                        }) }
                    </dl>
                </div>
            </section>

            <section class={class::SECTION}>
                <h2>{ "Built for real crates" }</h2>
                <div class={class::HIGHLIGHTS}>
                    { for HIGHLIGHTS.iter().map(|(title, text)| html! {
                        <div><h3>{ *title }</h3><p>{ *text }</p></div>
                    }) }
                </div>
            </section>

            <section class={class::START} id="start">
                <div class={class::START_INNER}>
                    <div>
                        <h2>{ "Add it to your crate" }</h2>
                        <p>
                            { "Start with a single error module, import because::Context, and \
                               attach messages where calls fail. See " }
                            <a href="#/manual/getting-started">{ "Getting started" }</a>
                            { " for a complete walkthrough." }
                        </p>
                        <p>
                            { "API reference on " }
                            <a href={DOCS_RS}>{ "docs.rs" }</a>
                            { ", releases on " }
                            <a href={CRATES_IO}>{ "crates.io" }</a>{ "." }
                        </p>
                    </div>
                    <Stack gap={Gap::Loose}>
                        <div>
                            <h3>{ "With cargo-edit" }</h3>
                            <Command text={CARGO_ADD} />
                        </div>
                        <div>
                            <h3>{ "In Cargo.toml" }</h3>
                            <Command text={CARGO_TOML} />
                        </div>
                        <div>
                            <h3>{ "Without std or alloc" }</h3>
                            <Command text={CARGO_NO_STD} />
                        </div>
                    </Stack>
                </div>
            </section>
        </main>
    }
}
