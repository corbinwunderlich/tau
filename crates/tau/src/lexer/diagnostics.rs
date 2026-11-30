use alloc::string::String;
use tau_macros::Diagnostic;

use crate::lexer::Base;

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "bad escape sequence")]
pub struct BadEscapeSequence;

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "unterminated escape sequence")]
pub struct UnterminatedEscapeSequence;

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "invalid hex escape sequence")]
pub struct InvalidHexEscapeSequence;

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "hex escape sequence cannot be larger than 0x7F")]
pub struct HexEscapeSequenceTooLarge;

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "bad {base} integer literal")]
pub struct BadIntegerLiteral {
    base: Base,
}

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "integer literal is too large")]
pub struct IntegerLiteralTooLarge;

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "expected `{expected}`, found {found}")]
pub struct UnexpectedToken {
    expected: &'static str,
    found: String,
}

#[derive(Diagnostic)]
#[diagnostic(severity = Error, msg = "invalid token")]
pub struct InvalidToken;
