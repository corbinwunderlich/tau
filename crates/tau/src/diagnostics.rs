use core::fmt;

use alloc::{boxed::Box, vec::Vec};

use crate::source;

pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
        })
    }
}

pub trait Diagnostic: fmt::Display {
    fn severity(&self) -> Severity;
}

#[derive(Default)]
pub struct Diagnostics {
    items: Vec<(Box<dyn Diagnostic>, source::Span)>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, diagnostic: impl Into<Box<dyn Diagnostic>>, span: source::Span) {
        const MAX_ERRORS: u16 = 20;

        if self.count() >= MAX_ERRORS {
            self.items.shrink_to_fit();

            return;
        }

        self.items.push((diagnostic.into(), span));
    }

    pub fn count(&self) -> u16 {
        self.items.len() as u16
    }
}

impl fmt::Display for Diagnostics {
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
