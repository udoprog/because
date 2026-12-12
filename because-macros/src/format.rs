use std::collections::BTreeSet;

use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Fields, LitStr, MetaList, Token};

use super::placeholder::{self, Placeholder, Reference};
use super::{ContextError, Ctxt, field};

/// The contents of a `#[message("...", args...)]` attribute, where everything
/// that the string refers to is in `args`.
pub(super) struct Format {
    pub(super) string: LitStr,
    pub(super) args: Vec<Arg>,
}

pub(super) struct Arg {
    pub(super) name: Option<Ident>,
    pub(super) value: Value,
}

pub(super) enum Value {
    Field {
        index: usize,
        /// If the string uses its `Display` implementation, maybe among others.
        is_displayed: bool,
    },
    /// Refers to fields through [`field::binding`].
    Expr(Expr),
}

/// A [`Format`] before it's been matched with the fields.
pub(super) struct Unresolved {
    string: LitStr,
    /// The attribute, but only with what comes after the string.
    rest: MetaList,
}

impl Unresolved {
    pub(super) fn parse(list: &MetaList) -> syn::Result<Self> {
        let (string, tokens) = list.parse_args_with(|input: ParseStream<'_>| {
            let string = input.parse::<LitStr>()?;

            if !string.suffix().is_empty() {
                let message = "the format string can't have a suffix";
                return Err(syn::Error::new_spanned(string, message));
            }

            if !input.is_empty() && !input.peek(Token![,]) {
                return Err(input.error("expected `,` after the format string"));
            }

            Ok((string, input.parse()?))
        })?;

        Ok(Self {
            string,
            rest: MetaList {
                tokens,
                ..list.clone()
            },
        })
    }

    pub(super) fn resolve(self, cx: &Ctxt, fields: &Fields) -> Result<Format, ContextError> {
        const TYPES: [&str; 11] = ["", "?", "x?", "X?", "x", "X", "o", "b", "e", "E", "p"];

        let Self { string, mut rest } = self;

        let value = string.value();
        let (placeholders, mut complete) = placeholder::parse(cx, &string, &value);

        for Placeholder { text, ty, .. } in &placeholders {
            if !TYPES.contains(ty) {
                cx.error(&string, &format!("unknown format `{ty}` in `{text}`"));
            }
        }

        // Without the arguments, there is no telling what the string refers to.
        rest.tokens = field::replace(cx, fields, rest.tokens)?;

        let args = rest.parse_args_with(|input: ParseStream<'_>| {
            input.parse::<Option<Token![,]>>()?;
            Punctuated::parse_terminated(input)
        });

        let args: Punctuated<ParsedArg, Token![,]> = args.map_err(|error| cx.report(error))?;
        let mut args = Args::new(cx, &string, fields, args);

        for placeholder in &placeholders {
            for reference in placeholder.references() {
                let field = match args.resolve(reference, placeholder.text) {
                    Ok(field) => field,
                    Err(message) => {
                        cx.error(&string, &message);
                        complete = false;
                        continue;
                    }
                };

                // Not the width or the precision, which are numbers.
                if placeholder.ty.is_empty() && std::ptr::eq(reference, &placeholder.value) {
                    args.displayed_fields.extend(field);
                }
            }
        }

        // Otherwise it could be meant by what has already been reported.
        if complete {
            for arg in args.unused() {
                arg.error(cx, &string, "this argument is never used in the string");
            }
        }

        Ok(Format {
            string: args.renumber(string, &value, &placeholders),
            args: args.into_args(),
        })
    }
}

/// An argument as it's written, except that the fields have been replaced.
struct ParsedArg {
    name: Option<Ident>,
    expr: Expr,
}

impl Parse for ParsedArg {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let is_named = input.peek(Ident::peek_any)
            && input.peek2(Token![=])
            && !input.peek2(Token![==])
            && !input.peek2(Token![=>]);

        let name = if is_named {
            let name = input.call(Ident::parse_any)?;
            input.parse::<Token![=]>()?;
            Some(name.unraw())
        } else {
            None
        };

        Ok(Self {
            name,
            expr: input.parse()?,
        })
    }
}

impl ParsedArg {
    /// Report something at the whole argument.
    fn error(&self, cx: &Ctxt, string: &LitStr, message: &str) {
        let Self { name, expr } = self;
        let name = name.iter();

        // The bindings resolve differently from what is around them, and spans
        // can only be joined if all of them resolve in the same way.
        let tokens = quote!(#(#name =)* #expr).into_iter().map(|mut token| {
            token.set_span(token.span().resolved_at(string.span()));
            token
        });

        cx.error(tokens.collect::<TokenStream>(), message);
    }
}

/// What the string can refer to, and what it does refer to.
struct Args<'a> {
    fields: &'a Fields,
    positional: Vec<ParsedArg>,
    named: Vec<ParsedArg>,
    used_fields: BTreeSet<usize>,
    displayed_fields: BTreeSet<usize>,
    used_positional: BTreeSet<usize>,
    used_named: BTreeSet<usize>,
}

impl<'a> Args<'a> {
    fn new(
        cx: &Ctxt,
        string: &LitStr,
        fields: &'a Fields,
        args: impl IntoIterator<Item = ParsedArg>,
    ) -> Self {
        let mut positional = Vec::new();
        let mut named = Vec::<ParsedArg>::new();

        for arg in args {
            let name = first_name(&arg.expr);

            if let Some(name) = name.filter(|name| is_field(fields, name)) {
                let message = format!("this field has to be written as `.{name}`, not `{name}`");
                cx.error(name, &message);
            }

            let Some(name) = &arg.name else {
                if !named.is_empty() {
                    arg.error(cx, string, "arguments without a name have to come first");
                }

                positional.push(arg);
                continue;
            };

            if named.iter().any(|other| other.name.as_ref() == Some(name)) {
                let message = format!("there already is an argument named `{name}`");
                arg.error(cx, string, &message);
                continue;
            }

            named.push(arg);
        }

        Self {
            fields,
            positional,
            named,
            used_fields: BTreeSet::new(),
            displayed_fields: BTreeSet::new(),
            used_positional: BTreeSet::new(),
            used_named: BTreeSet::new(),
        }
    }

    /// Find what's being referred to by the placeholder `text`, and return the
    /// index if it's a field.
    fn resolve(&mut self, reference: &Reference<'_>, text: &str) -> Result<Option<usize>, String> {
        let (index, number) = match reference {
            Reference::Name(name) => return self.resolve_name(name, text),
            Reference::Next(index) => (Some(*index), index.to_string()),
            Reference::Number { digits, .. } => (digits.parse().ok(), digits.to_string()),
        };

        let has_unnamed = matches!(self.fields, Fields::Unnamed(..)) && !self.fields.is_empty();

        let is_field = has_unnamed && self.positional.is_empty();

        let (used, len, kind) = if is_field {
            (&mut self.used_fields, self.fields.len(), "field")
        } else if !has_unnamed || matches!(reference, Reference::Next(..)) {
            (&mut self.used_positional, self.positional.len(), "argument")
        } else {
            return Err(format!(
                "`{text}` could mean the field or the argument `{number}`, \
                so the argument has to be given a name"
            ));
        };

        if let Some(index) = index.filter(|index| *index < len) {
            used.insert(index);
            return Ok(is_field.then_some(index));
        }

        let hint = match self.fields {
            Fields::Named(..) => ", and the fields have names",
            _ => "",
        };

        Err(format!("there is no {kind} `{number}` for `{text}`{hint}"))
    }

    fn resolve_name(&mut self, name: &str, text: &str) -> Result<Option<usize>, String> {
        let mut names = self.named.iter().map(|arg| arg.name.as_ref());

        // As in `path = .path.display()`, an argument can replace a field.
        if let Some(index) = names.position(|other| other.is_some_and(|other| other == name)) {
            self.used_named.insert(index);
            return Ok(None);
        }

        if let Some(index) = field::by_name(self.fields, name) {
            self.used_fields.insert(index);
            return Ok(Some(index));
        }

        let instead = if let Some(index) = field::by_underscore(self.fields, name) {
            if !self.positional.is_empty() {
                return Err(format!(
                    "the field in `{text}` has to be passed as an argument, as in `name = .{index}`"
                ));
            }

            index.to_string()
        } else if let Some(name) = name.strip_prefix("r#") {
            name.to_owned()
        } else if name.contains(is_symbol) {
            return Err(format!(
                "`{name}` in `{text}` is not a name, \
                and has to be passed as an argument, as in `name = value`"
            ));
        } else {
            return Err(format!(
                "there is no field or argument `{name}` for `{text}`"
            ));
        };

        let instead = text.replace(name, &instead);
        Err(format!("`{text}` has to be written as `{instead}`"))
    }

    fn unused(&self) -> impl Iterator<Item = &ParsedArg> {
        let positional = self.positional.iter().enumerate();
        let positional = positional.filter(|(index, _)| !self.used_positional.contains(index));
        let named = self.named.iter().enumerate();
        let named = named.filter(|(index, _)| !self.used_named.contains(index));
        positional.chain(named).map(|(_, arg)| arg)
    }

    /// The compiler rejects fields which are passed but not used, so if one is
    /// skipped, those after it get another number.
    ///
    /// In most cases the string stays the same, which makes it possible for the
    /// compiler to point into it.
    fn renumber(&self, string: LitStr, value: &str, placeholders: &[Placeholder<'_>]) -> LitStr {
        let mut used = self.used_fields.iter().enumerate();

        if !matches!(self.fields, Fields::Unnamed(..)) || used.all(|(n, index)| n == *index) {
            return string;
        }

        let mut out = String::new();
        let mut end = 0;

        for reference in placeholders.iter().flat_map(Placeholder::references) {
            let Reference::Number { digits, range } = reference else {
                continue;
            };

            let index = digits.parse::<usize>().ok();
            let number = self.used_fields.iter().position(|n| Some(*n) == index);

            if let Some(number) = number {
                out.push_str(value.get(end..range.start).unwrap_or_default());
                out.push_str(&number.to_string());
                end = range.end;
            }
        }

        out.push_str(value.get(end..).unwrap_or_default());
        LitStr::new(&out, string.span())
    }

    fn into_args(self) -> Vec<Arg> {
        let mut fields = Vec::new();

        for (index, field) in self.fields.iter().enumerate() {
            if self.used_fields.contains(&index) {
                fields.push(Arg {
                    name: field.ident.as_ref().map(Ident::unraw),
                    value: Value::Field {
                        index,
                        is_displayed: self.displayed_fields.contains(&index),
                    },
                });
            }
        }

        let [positional, named] = [self.positional, self.named].map(|args| {
            args.into_iter().map(|ParsedArg { name, expr }| Arg {
                name,
                value: Value::Expr(expr),
            })
        });

        // Those without a name come first, which are never both arguments and
        // fields.
        positional.chain(fields).chain(named).collect()
    }
}

/// The name that an expression like `path.len()` starts with. Names further
/// inside could have been declared by the expression itself.
fn first_name(mut expr: &Expr) -> Option<&Ident> {
    loop {
        expr = match expr {
            Expr::Path(path) => return path.path.get_ident(),
            Expr::Cast(expr) => &expr.expr,
            Expr::Field(expr) => &expr.base,
            Expr::Group(expr) => &expr.expr,
            Expr::Index(expr) => &expr.expr,
            Expr::MethodCall(expr) => &expr.receiver,
            Expr::Paren(expr) => &expr.expr,
            Expr::Reference(expr) => &expr.expr,
            Expr::Try(expr) => &expr.expr,
            Expr::Unary(expr) => &expr.expr,
            _ => return None,
        };
    }
}

/// Parsing the name instead would make the compiler report it as well.
fn is_symbol(c: char) -> bool {
    c.is_ascii() && !c.is_ascii_alphanumeric() && c != '_'
}

fn is_field(fields: &Fields, name: &Ident) -> bool {
    field::by_name(fields, &name.unraw().to_string()).is_some()
}
