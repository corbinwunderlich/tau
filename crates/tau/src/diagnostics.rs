use core::fmt;

use bumpalo::{Bump, collections::Vec};

use crate::source;

pub enum Severity {
    Error,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "error",
        })
    }
}

pub trait Diagnostic: fmt::Display {
    fn severity(&self) -> Severity;
}

pub struct DiagnosticEngine<'a> {
    arena: &'a Bump,
    items: Vec<'a, (&'a dyn Diagnostic, source::Span)>,
}

impl<'a> DiagnosticEngine<'a> {
    #[must_use]
    pub fn new(arena: &'a Bump) -> Self {
        Self {
            arena,
            items: Vec::new_in(arena),
        }
    }

    pub fn add(&mut self, diagnostic: impl Diagnostic + 'a) -> Result<u16, ()> {
        const MAX_ERRORS: u16 = 20;

        if self.count() >= MAX_ERRORS {
            self.items.shrink_to_fit();

            return Err(());
        }

        self.items
            .push((self.arena.alloc(diagnostic), source::Span::default()));

        Ok(self.items.len() as u16 - 1)
    }

    pub fn add_spanned(
        &mut self,
        diagnostic: impl Diagnostic + 'a,
        span: source::Span,
    ) -> Result<(), ()> {
        let id = self.add(diagnostic)?;
        self.span(id, span);

        Ok(())
    }

    #[must_use]
    pub fn count(&self) -> u16 {
        self.items.len() as u16
    }

    pub fn span(&mut self, diagnostic: u16, span: source::Span) {
        self.items[diagnostic as usize].1 = span;
    }
}

impl fmt::Display for DiagnosticEngine<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (diagnostic, span) in &self.items {
            diagnostic.severity().fmt(f)?;
            write!(f, " @ {}..{}: ", span.start.offset, span.end.offset)?;
            diagnostic.fmt(f)?;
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
    #[diagnostic(severity = Error, msg = "test")]
    struct TestDiagnostic;

    #[test]
    fn test_add() {
        let arena = Bump::new();

        let mut diagnostics = DiagnosticEngine::new(&arena);

        for i in 0..20 {
            diagnostics.add(TestDiagnostic::new()).unwrap();

            check!(diagnostics.items.len() == i + 1);
        }

        check!(diagnostics.items.len() == 20);

        check!(diagnostics.add(TestDiagnostic::new()).is_err());

        check!(diagnostics.items.len() == 20);
    }
}
