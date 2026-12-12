#[derive(because::Message)]
enum Message {
    #[message("Reading {file}")]
    UnknownName { path: String },
    #[message("Reading {file} of {} and {path}, then {0:?}")]
    Many { path: String },
    #[message("Reading {path:>width$.precision$}")]
    UnknownCounts { path: String },
    #[message("Reading {r#type}")]
    Raw { r#type: String },
    #[message("Reading {path.len()} and {it's}")]
    Expression { path: String },
    #[message("Writing {1}")]
    UnknownNumber(String),
    #[message("Writing {} to {} and {}")]
    TooMany(String),
    #[message("Writing {0:1$}")]
    UnknownWidth(String),
    #[message("Writing {_0:?} to {_1}")]
    Underscore(String),
    #[message("Writing {_0} and {}", .0.len())]
    UnderscoreWithArgument(String),
    #[message("Writing {0} and {}", .0.len())]
    Ambiguous(String),
    #[message("Writing {} and {}", .0.len())]
    TooManyForArguments(String),
    #[message("Closing {} and {0} and {name}")]
    Unit,
    #[message("Closing {}", name = 1)]
    OnlyNamed,
}

fn main() {}
