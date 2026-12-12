use std::ops::Range;

use syn::LitStr;

use super::Ctxt;

/// Something like `{0:>1$}` in a format string.
pub(super) struct Placeholder<'s> {
    /// All of it, including the braces.
    pub(super) text: &'s str,
    pub(super) value: Reference<'s>,
    width: Option<Reference<'s>>,
    precision: Option<Reference<'s>>,
    /// What comes last in the format, like the `?` in `{:>4?}`.
    pub(super) ty: &'s str,
}

impl<'s> Placeholder<'s> {
    /// Everything it refers to, in the order of the string.
    pub(super) fn references(&self) -> impl Iterator<Item = &Reference<'s>> {
        let counts = self.width.iter().chain(&self.precision);
        std::iter::once(&self.value).chain(counts)
    }
}

pub(super) enum Reference<'s> {
    Name(&'s str),
    /// The range is the one of the digits in the string.
    Number {
        digits: &'s str,
        range: Range<usize>,
    },
    /// Not written out, so this is how many there were before it.
    Next(usize),
}

/// Find the placeholders in `value`, which is the value of `string`. This also
/// returns if all of them could be understood.
pub(super) fn parse<'s>(
    cx: &Ctxt,
    string: &LitStr,
    value: &'s str,
) -> (Vec<Placeholder<'s>>, bool) {
    let mut placeholders = Vec::new();
    let mut complete = true;

    let mut cursor = Cursor {
        string: value,
        rest: value,
        next: 0,
    };

    loop {
        cursor.take_while(is_text);
        let start = cursor.position();

        let error = if cursor.eat('{') {
            if cursor.eat('{') {
                continue;
            }

            let result = cursor.placeholder(start);

            let message = match result {
                Ok(placeholder) => {
                    placeholders.push(placeholder);
                    continue;
                }
                Err(message) => message,
            };

            cursor.take_while(is_text);
            let is_closed = cursor.eat('}');
            let text = cursor.since(start);

            if is_closed {
                format!("{message} `{text}`")
            } else {
                format!("`{text}` is missing a `}}`, or its `{{` has to be written as `{{{{`")
            }
        } else if cursor.eat('}') {
            if cursor.eat('}') {
                continue;
            }

            String::from("a `}` without a `{` has to be written as `}}`")
        } else {
            break;
        };

        cx.error(string, &error);
        complete = false;
    }

    (placeholders, complete)
}

fn is_text(c: char) -> bool {
    !matches!(c, '{' | '}')
}

struct Cursor<'s> {
    string: &'s str,
    rest: &'s str,
    /// How many references there are so far which aren't written out.
    next: usize,
}

impl<'s> Cursor<'s> {
    fn position(&self) -> usize {
        self.string.len().saturating_sub(self.rest.len())
    }

    fn since(&self, start: usize) -> &'s str {
        self.string.get(start..self.position()).unwrap_or_default()
    }

    fn eat(&mut self, c: char) -> bool {
        let rest = self.rest.strip_prefix(c);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    fn take_while(&mut self, f: impl Fn(char) -> bool) -> &'s str {
        let start = self.position();
        self.rest = self.rest.trim_start_matches(f);
        self.since(start)
    }

    /// Parse what comes after the `{` at `start`, with the grammar documented in
    /// `std::fmt`. The message of an error is followed by the placeholder.
    fn placeholder(&mut self, start: usize) -> Result<Placeholder<'s>, &'static str> {
        let value = self.number().or_else(|| {
            let name = self.take_while(|c| is_text(c) && c != ':' && !c.is_whitespace());
            (!name.is_empty()).then_some(Reference::Name(name))
        });

        self.take_while(char::is_whitespace);

        let mut width = None;
        let mut precision = None;
        let mut ty = "";

        if self.eat(':') {
            self.fill_and_align();
            let _ = self.eat('+') || self.eat('-');
            self.eat('#');

            if !self.rest.starts_with("0$") {
                self.eat('0');
            }

            width = self.count()?;

            if self.eat('.') {
                precision = if self.eat('*') {
                    Some(self.next())
                } else {
                    self.count()?
                };
            }

            ty = self.take_while(|c| is_text(c) && !c.is_whitespace());
            self.take_while(char::is_whitespace);
        }

        if !self.eat('}') {
            return Err("expected a name or a number and then the format, as in `{name:?}`, not");
        }

        Ok(Placeholder {
            text: self.since(start),
            // In `{:.*}` the precision comes before the value.
            value: value.unwrap_or_else(|| self.next()),
            width,
            precision,
            ty,
        })
    }

    fn next(&mut self) -> Reference<'s> {
        let next = self.next;
        self.next = next.saturating_add(1);
        Reference::Next(next)
    }

    fn number(&mut self) -> Option<Reference<'s>> {
        let start = self.position();
        let digits = self.take_while(|c| c.is_ascii_digit());
        let range = start..self.position();
        (!digits.is_empty()).then_some(Reference::Number { digits, range })
    }

    fn fill_and_align(&mut self) {
        const ALIGN: [char; 3] = ['<', '^', '>'];

        let mut after_fill = self.rest.chars();
        after_fill.next();

        // The fill can be anything, also one of these or a brace.
        let aligned = after_fill.as_str().strip_prefix(ALIGN);
        let aligned = aligned.or_else(|| self.rest.strip_prefix(ALIGN));
        self.rest = aligned.unwrap_or(self.rest);
    }

    /// Parse the width or precision, and return what it refers to if it isn't
    /// just a number.
    fn count(&mut self) -> Result<Option<Reference<'s>>, &'static str> {
        if let Some(number) = self.number() {
            return match number {
                number if self.eat('$') => Ok(Some(number)),
                Reference::Number { digits, .. } if digits.parse::<u16>().is_err() => {
                    Err("the width or precision is too large in")
                }
                _ => Ok(None),
            };
        }

        let rest = self.rest;
        let name = self.take_while(|c| is_text(c) && c != '$' && c != '.' && !c.is_whitespace());

        if !name.is_empty() && self.eat('$') {
            return Ok(Some(Reference::Name(name)));
        }

        // It was the type.
        self.rest = rest;
        Ok(None)
    }
}
