use alloc::borrow::Cow;
use core::{
    cell::{Cell, RefCell},
    fmt,
};

use bumpalo::{
    Bump,
    collections::{Vec, vec},
};

use crate::source;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Fatal,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Fatal => "fatal",
            Self::Error => "error",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Code {
    name: &'static str,
}

impl Code {
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

pub trait Diagnostic {
    fn severity(&self) -> Severity;
    fn code(&self) -> Code;
    fn span(&self) -> source::Span;
    fn msg(&self) -> Cow<'static, str>;
}

pub trait UnspannedDiagnostic: Diagnostic {
    fn attach_span(&mut self, span: source::Span);
}

#[derive(Debug)]
pub struct TooManyErrors;

pub struct DiagnosticEngine<'a> {
    arena: &'a Bump,
    items: RefCell<Vec<'a, &'a dyn Diagnostic>>,

    fatal: Cell<bool>,
}

impl<'a> DiagnosticEngine<'a> {
    #[must_use]
    pub fn new(arena: &'a Bump) -> Self {
        Self {
            arena,
            items: RefCell::new(Vec::new_in(arena)),

            fatal: Cell::new(false),
        }
    }

    pub fn create(
        &self,
        diagnostic: impl UnspannedDiagnostic + 'a,
    ) -> &'a mut dyn UnspannedDiagnostic {
        self.arena.alloc(diagnostic)
    }

    fn push(&self, diagnostic: &'a dyn Diagnostic) {
        if diagnostic.severity() == Severity::Fatal {
            self.fatal.set(true);
        }

        self.items.borrow_mut().push(diagnostic);
    }

    pub fn emit(&self, diagnostic: &'a dyn Diagnostic) -> Result<(), TooManyErrors> {
        const MAX_ERRORS: u16 = 20;

        if self.count() + 1 >= MAX_ERRORS {
            if self.count() + 1 == MAX_ERRORS {
                self.push(diagnostic);

                self.fatal.set(true);

                self.items.borrow_mut().shrink_to_fit();
            }

            return Err(TooManyErrors);
        }

        self.push(diagnostic);

        Ok(())
    }

    pub fn create_and_emit(
        &self,
        diagnostic: impl UnspannedDiagnostic + 'a,
    ) -> Result<(), TooManyErrors> {
        self.emit(self.create(diagnostic))
    }

    pub const fn is_fatal(&self) -> bool {
        self.fatal.get()
    }

    #[must_use]
    pub fn count(&self) -> u16 {
        self.items.borrow().len() as u16
    }
}

impl<'a> IntoIterator for DiagnosticEngine<'a> {
    type Item = &'a dyn Diagnostic;
    type IntoIter = vec::IntoIter<'a, Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_inner().into_iter()
    }
}

impl fmt::Display for DiagnosticEngine<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for diagnostic in self.items.borrow().iter() {
            let span = diagnostic.span();

            diagnostic.severity().fmt(f)?;
            write!(
                f,
                "[{}] @ {}..{}: ",
                diagnostic.code(),
                span.start.offset,
                span.end.offset
            )?;
            f.write_str(&diagnostic.msg())?;
            f.write_str("\n")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use assert2::check;
    use tau_macros::Diagnostic;

    use super::*;

    #[derive(Diagnostic)]
    #[diag(severity = Error, code = "test_diagnostic", msg = "test")]
    struct TestDiagnostic {
        span: source::Span,
    }

    #[test]
    fn test_add() {
        let arena = Bump::new();

        let diagnostics = DiagnosticEngine::new(&arena);

        for i in 0..19 {
            diagnostics.create_and_emit(TestDiagnostic::new()).unwrap();

            check!(diagnostics.items.borrow().len() == i + 1);
        }

        check!(diagnostics.items.borrow().len() == 19);

        check!(diagnostics.create_and_emit(TestDiagnostic::new()).is_err());

        check!(diagnostics.items.borrow().len() == 20);

        check!(diagnostics.create_and_emit(TestDiagnostic::new()).is_err());

        check!(diagnostics.items.borrow().len() == 20);
    }
}
