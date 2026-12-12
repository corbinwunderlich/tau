use tau_macros::Diagnostic;

use crate::{
    lexer::{Base, token::Token},
    source,
};

#[derive(Diagnostic)]
#[diag(severity = Error, code = "bad_escape_sequence", msg = "bad escape sequence")]
pub struct BadEscapeSequence {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, code = "unterminated_escape_sequence", msg = "unterminated escape sequence")]
pub struct UnterminatedEscapeSequence {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, code = "invalid_hex_escape_sequence", msg = "invalid hex escape sequence")]
pub struct InvalidHexEscapeSequence {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, code = "hex_escape_sequence_too_large", msg = "hex escape sequence cannot be larger than 0x7F")]
pub struct HexEscapeSequenceTooLarge {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, code = "bad_integer_literal", msg = "bad {base} integer literal")]
pub struct BadIntegerLiteral {
    span: source::Span,

    base: Base,
}

#[derive(Diagnostic)]
#[diag(severity = Error, code = "integer_literal_too_large", msg = "integer literal is too large")]
pub struct IntegerLiteralTooLarge {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(severity = Error, code = "unterminated_string", msg = r#"expected terminating `"`, found {found}"#)]
pub struct UnterminatedString {
    span: source::Span,

    found: Token,
}

#[derive(Diagnostic)]
#[diag(severity = Error, code = "invalid_token", msg = "invalid token")]
pub struct InvalidToken {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "bang_instead_of_not",
    msg = "invalid token `!`",
    note = "C-style languages use `!` as the negation operator; tau uses the `not` keyword",
    help = "use the `not` keyword instead of `!`"
)]
pub struct BangUsedInsteadOfNot {
    span: source::Span,
}
