use alloc::{borrow::Cow, boxed::Box, vec::Vec};
use core::{
    cell::{Cell, RefCell},
    fmt,
};

use bumpalo::{
    Bump,
    collections::{Vec as BumpVec, vec},
};

use crate::{
    diagnostics::renderer::Renderer,
    lexer::pool::{self, Pool},
    source,
};
use tau_macros::Diagnostic;

pub mod renderer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Fatal,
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

pub struct Label {
    pub span: source::Span,
    pub message: &'static str,
}

pub trait Diagnostic {
    fn severity(&self) -> Severity;
    fn code(&self) -> Code;
    fn spans(&self) -> Cow<'_, [source::Span]> {
        Cow::Borrowed(&[])
    }
    fn msg(&self, pool: &Pool<pool::Resolved>) -> Cow<'_, str>;
    fn labels(&self) -> Vec<Label> {
        Vec::new()
    }
    fn note(&self) -> Option<&'static str> {
        None
    }
    fn help(&self) -> Option<&'static str> {
        None
    }

    fn emit<'a>(self, diagnostics: &DiagnosticEngine<'a>)
    where
        Self: Sized + 'a,
    {
        diagnostics.emit(diagnostics.create_spanned(self));
    }
}

pub trait UnspannedDiagnostic: Diagnostic {
    fn attach_span(&mut self, span: source::Span);
}

pub trait DiagnosticFmt {
    fn fmt(&self, pool: &Pool<pool::Resolved>, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

impl<T: fmt::Display> DiagnosticFmt for T {
    fn fmt(&self, _pool: &Pool<pool::Resolved>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

#[derive(Diagnostic)]
#[diag(
    severity = Fatal,
    code = "too_many_errors",
    msg = "too many errors; stopping now",
)]
struct TooManyErrors {}

pub struct DiagnosticEngine<'a> {
    arena: &'a Bump,
    items: RefCell<BumpVec<'a, &'a dyn Diagnostic>>,

    fatal: Cell<bool>,
    err: Cell<bool>,
}

impl<'a> DiagnosticEngine<'a> {
    #[must_use]
    pub fn new(arena: &'a Bump) -> Self {
        Self {
            arena,
            items: RefCell::new(BumpVec::new_in(arena)),

            fatal: Cell::new(false),
            err: Cell::new(false),
        }
    }

    pub fn create(
        &self,
        diagnostic: impl UnspannedDiagnostic + 'a,
    ) -> &'a mut dyn UnspannedDiagnostic {
        self.arena.alloc(diagnostic)
    }

    pub fn create_spanned(&self, diagnostic: impl Diagnostic + 'a) -> &'a dyn Diagnostic {
        self.arena.alloc(diagnostic)
    }

    fn set_fatal(&self) {
        self.fatal.set(true);

        self.set_err();
    }

    fn set_err(&self) {
        self.err.set(true);
    }

    fn push(&self, diagnostic: &'a dyn Diagnostic) {
        match diagnostic.severity() {
            Severity::Fatal => self.set_fatal(),
            Severity::Error => self.set_err(),
        }

        self.items.borrow_mut().push(diagnostic);
    }

    pub fn emit(&self, diagnostic: &'a dyn Diagnostic) {
        const MAX_ERRORS: u16 = 20;

        match self.count() + 1 {
            0..MAX_ERRORS => self.push(diagnostic),
            MAX_ERRORS => {
                self.push(diagnostic);

                self.push(TooManyErrors::new_spanned_in(self));
                self.set_fatal();

                self.items.borrow_mut().shrink_to_fit();
            }
            _ => {}
        }
    }

    pub const fn is_fatal(&self) -> bool {
        self.fatal.get()
    }

    pub const fn is_err(&self) -> bool {
        self.err.get()
    }

    #[must_use]
    pub fn count(&self) -> u16 {
        self.items.borrow().len() as u16
    }

    pub fn render(
        &self,
        map: &source::Map,
        pool: &Pool<pool::Resolved>,
        renderer: &impl Renderer,
    ) -> Box<[Box<str>]> {
        let mut rendered_diagnostics = Vec::new();

        for diagnostic in self.items.borrow().iter().copied() {
            rendered_diagnostics.push(renderer.render(map, pool, diagnostic));
        }

        rendered_diagnostics.into_boxed_slice()
    }
}

impl<'a> IntoIterator for DiagnosticEngine<'a> {
    type Item = &'a dyn Diagnostic;
    type IntoIter = vec::IntoIter<'a, Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_inner().into_iter()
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
            TestDiagnostic::new().emit(&diagnostics);
            check!(!diagnostics.is_fatal());

            check!(diagnostics.items.borrow().len() == i + 1);
        }

        check!(diagnostics.items.borrow().len() == 19);

        TestDiagnostic::new().emit(&diagnostics);
        check!(diagnostics.is_fatal());

        check!(diagnostics.items.borrow().len() == 21);

        TestDiagnostic::new().emit(&diagnostics);
        check!(diagnostics.is_fatal());

        check!(diagnostics.items.borrow().len() == 21);
    }
}
