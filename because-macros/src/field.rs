use std::iter::Peekable;

use proc_macro2::token_stream::IntoIter;
use proc_macro2::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};
use quote::{TokenStreamExt, quote};
use syn::Fields;
use syn::ext::IdentExt;

use super::{ContextError, Ctxt};

/// The variable that the field with the given index is bound to.
pub(super) fn binding(index: usize, span: Span) -> Ident {
    let span = Span::mixed_site().located_at(span);
    Ident::new(&format!("__field{index}"), span)
}

pub(super) fn by_name(fields: &Fields, name: &str) -> Option<usize> {
    let mut idents = fields.iter().map(|field| field.ident.as_ref());
    idents.position(|ident| ident.is_some_and(|ident| ident.unraw() == name))
}

/// The unnamed field that a name like `_0` is meant to be.
pub(super) fn by_underscore(fields: &Fields, name: &str) -> Option<usize> {
    by_index(fields, name.strip_prefix('_')?)
}

fn by_index(fields: &Fields, index: &str) -> Option<usize> {
    let index = parse_index(index)?;
    (matches!(fields, Fields::Unnamed(..)) && index < fields.len()).then_some(index)
}

/// Parse an index the way it's written to access a field, so not `00` or `0u8`.
fn parse_index(string: &str) -> Option<usize> {
    let index = string.parse::<usize>().ok()?;
    (index.to_string() == string).then_some(index)
}

/// Replace fields like `.0` and `.name` with their [`binding`] in the arguments
/// of a format string.
///
/// This fails if something isn't a field, but not if there is no such field.
pub(super) fn replace(
    cx: &Ctxt,
    fields: &Fields,
    tokens: TokenStream,
) -> Result<TokenStream, ContextError> {
    let mut replace = Replace {
        cx,
        fields,
        invalid: None,
    };

    let tokens = replace.stream(tokens);

    match replace.invalid {
        Some(error) => Err(error),
        None => Ok(tokens),
    }
}

struct Replace<'a> {
    cx: &'a Ctxt,
    fields: &'a Fields,
    invalid: Option<ContextError>,
}

type Tokens = Peekable<IntoIter>;

impl Replace<'_> {
    /// What comes before `.0` says if it's a field of the message, or of some
    /// other expression. If this gets it wrong, the result isn't a valid
    /// expression, so it's reported when it's parsed.
    fn stream(&mut self, tokens: TokenStream) -> TokenStream {
        let mut out = TokenStream::new();
        let mut tokens = tokens.into_iter().peekable();
        // If an expression can start here.
        let mut start = true;

        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Group(group) => {
                    let stream = self.stream(group.stream());
                    let mut replaced = Group::new(group.delimiter(), stream);
                    replaced.set_span(group.span());
                    out.append(replaced);
                    start = false;
                }
                TokenTree::Literal(literal) => {
                    out.append(literal);
                    start = false;
                }
                TokenTree::Ident(ident) => {
                    self.check_ident(&ident, tokens.clone());

                    start = matches!(
                        ident.to_string().as_str(),
                        "break" | "const" | "if" | "in" | "match" | "mut" | "return" | "while"
                    );

                    out.append(ident);
                }
                TokenTree::Punct(punct) => {
                    let is_double = punct.spacing() == Spacing::Joint
                        && is_punct(tokens.peek(), punct.as_char());

                    match punct.as_char() {
                        // A range, which can be `..`, `..=` or `...`.
                        '.' if is_double => {
                            out.append(punct);
                            out.extend(tokens.next());
                            start = true;
                        }
                        '.' if start => {
                            self.field(&punct, &mut tokens, &mut out);
                            start = false;
                        }
                        '.' => {
                            out.append(punct);
                            out.extend(tokens.next());
                        }
                        // A label, as in `break 'label .0`.
                        '\'' => {
                            out.append(punct);
                            out.extend(tokens.next());
                            start = true;
                        }
                        ':' if is_double => {
                            out.append(punct);
                            out.extend(tokens.next());
                            start = false;

                            if is_punct(tokens.peek(), '<') {
                                skip_generics(&mut tokens, &mut out);
                            }
                        }
                        c => {
                            out.append(punct);
                            start = c != '?';
                        }
                    }
                }
            }
        }

        out
    }

    /// Replace the field that comes after the `dot`.
    fn field(&mut self, dot: &Punct, tokens: &mut Tokens, out: &mut TokenStream) {
        let token = tokens.next_if(|token| !matches!(token, TokenTree::Punct(..)));

        let Some(member) = token.as_ref().and_then(Member::new) else {
            let message = "expected a field, as in `.0` or `.name`";
            self.invalid = Some(self.cx.error(quote!(#dot #token), message));
            return;
        };

        let index = member.find(self.fields).unwrap_or_else(|| {
            let message = format!("there is no field `.{}`", member.name);
            self.cx.error(quote!(#dot #token), &message);
            // Any of them will do, to be able to parse the rest.
            0
        });

        out.append(binding(index, member.span));

        for index in member.rest {
            let mut index = Literal::usize_unsuffixed(index);
            index.set_span(member.span);
            out.extend(quote!(#dot #index));
        }
    }

    /// Report the other ways someone could try to refer to a field.
    fn check_ident(&self, ident: &Ident, mut after: Tokens) {
        if let Some(index) = by_underscore(self.fields, &ident.to_string()) {
            // It can be the name of an argument, as in `_0 = 1`.
            let is_name =
                is_punct(after.next().as_ref(), '=') && !is_punct(after.next().as_ref(), '=');

            if !is_name {
                let message = format!("this field has to be written as `.{index}`, not `{ident}`");
                self.cx.error(ident, &message);
            }

            return;
        }

        if ident != "self" || !is_punct(after.next().as_ref(), '.') {
            return;
        }

        let Some(token) = after.next() else {
            return;
        };

        let Some(member) = Member::new(&token) else {
            return;
        };

        // There can be a method with the same name.
        let is_method = match after.next() {
            Some(TokenTree::Group(group)) => group.delimiter() == Delimiter::Parenthesis,
            token => is_punct(token.as_ref(), ':'),
        };

        if !is_method && member.find(self.fields).is_some() {
            let name = &member.name;
            let message = format!("this field has to be written as `.{name}`, not `self.{name}`");
            self.cx.error(quote!(#ident.#token), &message);
        }
    }
}

/// What comes after the dot in `.name`, `.0` and `.0.1`.
struct Member {
    name: String,
    /// The fields of the field, since `0.1` is a single token.
    rest: Vec<usize>,
    span: Span,
}

impl Member {
    fn new(token: &TokenTree) -> Option<Self> {
        let span = token.span();

        match token {
            TokenTree::Ident(ident) => Some(Self {
                name: ident.unraw().to_string(),
                rest: Vec::new(),
                span,
            }),
            TokenTree::Literal(literal) => {
                let literal = literal.to_string();
                let mut indexes = literal.split('.').map(parse_index);

                Some(Self {
                    name: indexes.next()??.to_string(),
                    rest: indexes.collect::<Option<_>>()?,
                    span,
                })
            }
            // Comes from a macro, where `$index` can be a literal in a group.
            TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
                let mut tokens = group.stream().into_iter();
                let member = Self::new(&tokens.next()?)?;
                tokens.next().is_none().then_some(member)
            }
            _ => None,
        }
    }

    fn find(&self, fields: &Fields) -> Option<usize> {
        by_name(fields, &self.name).or_else(|| by_index(fields, &self.name))
    }
}

fn is_punct(token: Option<&TokenTree>, c: char) -> bool {
    matches!(token, Some(TokenTree::Punct(punct)) if punct.as_char() == c)
}

/// Skip the generics in `Vec::<u8>`, since the `>` isn't an operator.
fn skip_generics(tokens: &mut Tokens, out: &mut TokenStream) {
    let mut depth = 0usize;
    let mut after_dash = false;

    for token in tokens {
        if is_punct(Some(&token), '<') {
            depth = depth.saturating_add(1);
        } else if is_punct(Some(&token), '>') && !after_dash {
            depth = depth.saturating_sub(1);
        }

        after_dash = is_punct(Some(&token), '-');
        out.append(token);

        if depth == 0 {
            break;
        }
    }
}
