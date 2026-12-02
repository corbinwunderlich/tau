use alloc::string::String;
use tau_macros::Diagnostic;

use crate::{lexer::Base, source};

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "bad escape sequence")]
pub struct BadEscapeSequence {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "unterminated escape sequence")]
pub struct UnterminatedEscapeSequence {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "invalid hex escape sequence")]
pub struct InvalidHexEscapeSequence {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "hex escape sequence cannot be larger than 0x7F")]
pub struct HexEscapeSequenceTooLarge {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "bad {base} integer literal")]
pub struct BadIntegerLiteral {
    span: source::Span,

    base: Base,
}

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "integer literal is too large")]
pub struct IntegerLiteralTooLarge {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "expected `{expected}`, found {found}")]
pub struct UnexpectedToken {
    span: source::Span,

    expected: &'static str,
    found: String,
}

#[derive(Diagnostic)]
#[diag(severity = Error, msg = "invalid token")]
pub struct InvalidToken {
    span: source::Span,
}
