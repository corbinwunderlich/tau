use core::fmt;

use alloc::{boxed::Box, vec::Vec};

use crate::source;

pub enum Severity {
    Error,
    Warning,
}

pub trait Diagnostic: fmt::Display {
    fn severity(&self) -> Severity;
    fn span(&self) -> source::Span;
}

#[derive(Default)]
pub struct Diagnostics {
    items: Vec<Box<dyn Diagnostic>>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, diagnostic: impl Into<Box<dyn Diagnostic>>) {
        const MAX_ERRORS: u16 = 20;

        if self.count() >= MAX_ERRORS {
            return;
        }

        self.items.push(diagnostic.into());
    }

    pub fn count(&self) -> u16 {
        self.items.len() as u16
    }
}
