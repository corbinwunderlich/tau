use alloc::string::String;
use core::fmt;

use crate::{
    diagnostics::{self, Diagnostic},
    lexer::Base,
    source,
};

pub struct BadEscapeSequence {
    span: source::Span,
}

impl BadEscapeSequence {
    pub fn new(span: source::Span) -> Self {
        Self { span }
    }
}

impl fmt::Display for BadEscapeSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bad escape sequence")
    }
}

impl Diagnostic for BadEscapeSequence {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}

pub struct UnterminatedEscapeSequence {
    span: source::Span,
}

impl UnterminatedEscapeSequence {
    pub fn new(span: source::Span) -> Self {
        Self { span }
    }
}

impl fmt::Display for UnterminatedEscapeSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unterminated escape sequence")
    }
}

impl Diagnostic for UnterminatedEscapeSequence {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}

pub struct InvalidHexEscapeSequence {
    span: source::Span,
}

impl InvalidHexEscapeSequence {
    pub fn new(span: source::Span) -> Self {
        Self { span }
    }
}

impl fmt::Display for InvalidHexEscapeSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid hex escape sequence")
    }
}

impl Diagnostic for InvalidHexEscapeSequence {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}

pub struct BadIntegerLiteral {
    span: source::Span,

    base: Base,
}

impl BadIntegerLiteral {
    pub fn new(span: source::Span, base: Base) -> Self {
        Self { span, base }
    }
}

impl fmt::Display for BadIntegerLiteral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad {} integer literal", self.base)
    }
}

impl Diagnostic for BadIntegerLiteral {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}

pub struct IntegerLiteralTooLarge {
    span: source::Span,
}

impl IntegerLiteralTooLarge {
    pub fn new(span: source::Span) -> Self {
        Self { span }
    }
}

impl fmt::Display for IntegerLiteralTooLarge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("integer literal is too large")
    }
}

impl Diagnostic for IntegerLiteralTooLarge {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}

pub struct EmptyCharacterLiteral {
    span: source::Span,
}

impl EmptyCharacterLiteral {
    pub fn new(span: source::Span) -> Self {
        Self { span }
    }
}

impl fmt::Display for EmptyCharacterLiteral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("empty character literal")
    }
}

impl Diagnostic for EmptyCharacterLiteral {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}

pub struct UnexpectedToken {
    span: source::Span,

    expected: &'static str,
    found: String,
}

impl UnexpectedToken {
    pub fn new(span: source::Span, expected: &'static str, found: String) -> Self {
        Self {
            span,
            expected,
            found,
        }
    }
}

impl fmt::Display for UnexpectedToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected {}, found {}", self.expected, self.found)
    }
}

impl Diagnostic for UnexpectedToken {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}

pub struct InvalidToken {
    span: source::Span,
}

impl InvalidToken {
    pub fn new(span: source::Span) -> Self {
        Self { span }
    }
}

impl fmt::Display for InvalidToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid token")
    }
}

impl Diagnostic for InvalidToken {
    fn level(&self) -> diagnostics::Level {
        diagnostics::Level::Error
    }

    fn span(&self) -> source::Span {
        self.span
    }
}
