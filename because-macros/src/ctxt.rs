use std::cell::Cell;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::Error;

/// Says that something went wrong, while the details are in the [`Ctxt`].
///
/// The only ways to get one are to report an error and [`Ctxt::check`], so that
/// returning it never loses an error.
pub(super) struct ContextError(());

/// Collects the errors of a derive, so that all of them are reported at once.
///
/// This is a [`Cell`] since borrowing a `RefCell` can panic.
#[derive(Default)]
pub(super) struct Ctxt {
    errors: Cell<Option<Error>>,
}

impl Ctxt {
    /// Report `message` at `tokens`. The caller can carry on to find more
    /// errors, or return the [`ContextError`] if it has nothing to go on with.
    pub(super) fn error(&self, tokens: impl ToTokens, message: &str) -> ContextError {
        self.report(Error::new_spanned(tokens, message))
    }

    pub(super) fn report(&self, error: Error) -> ContextError {
        let errors = match self.errors.take() {
            Some(mut errors) => {
                errors.combine(error);
                errors
            }
            None => error,
        };

        self.errors.set(Some(errors));
        ContextError(())
    }

    /// Fails if anything has been reported.
    pub(super) fn check(&self) -> Result<(), ContextError> {
        let errors = self.errors.take();

        let result = match &errors {
            Some(..) => Err(ContextError(())),
            None => Ok(()),
        };

        self.errors.set(errors);
        result
    }

    pub(super) fn into_compile_error(self) -> TokenStream {
        self.errors
            .into_inner()
            .map(Error::into_compile_error)
            .unwrap_or_default()
    }
}
