use alloc::{boxed::Box, format};
use core::fmt;

use tau_macros::Diagnostic;

use crate::{lexer::token::Token, source};

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "expected {expected}, found {found}")]
pub struct UnexpectedToken<Expected: fmt::Display + 'static, Found: fmt::Display + 'static> {
    span: source::Span,

    expected: Expected,
    found: Found,
}

pub struct OneOf<const N: usize>([Box<str>; N]);

impl<const N: usize> OneOf<N> {
    pub fn new(tokens: [Token; N]) -> Self {
        Self(tokens.map(|token| format!("{token}").into_boxed_str()))
    }
}

impl<const N: usize> fmt::Display for OneOf<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.as_slice() {
            [] => f.write_str("null"),
            [only] => f.write_str(only),
            [a, b] => write!(f, "{a} or {b}"),
            [init @ .., last] => {
                for item in init {
                    write!(f, "{item}, ")?;
                }

                write!(f, "or {last}")
            }
        }
    }
}

pub const MAX_DEPTH: u16 = 256;

#[derive(Diagnostic)]
#[diag(severity = Fatal, msg = "syntax depth exceeded maximum of {MAX_DEPTH}")]
pub struct MaxDepthExceeded {
    span: source::Span,
}
