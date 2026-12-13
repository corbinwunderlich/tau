use tau_macros::Diagnostic;

use crate::{lexer::token::Token, source};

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
#[diag(
    severity = Error,
    code = "invalid_hex_escape_sequence",
    msg = "invalid hex escape sequence",
    note = "hex escape sequences can only contain digits and case-insensitive letters A through F"
)]
pub struct InvalidHexEscapeSequence {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "hex_escape_sequence_too_large",
    msg = "hex escape sequence is too large",
    note = "the maximum size for hex escape sequences is 0x7F, or 127"
)]
pub struct HexEscapeSequenceTooLarge {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "integer_literal_missing_digits",
    msg = "integer literal is missing digits",
    note = "an integer literal cannot just contain a radix prefix",
    help = "add some digits"
)]
pub struct IntegerLiteralMissingDigits {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "bad_decimal_integer_literal",
    msg = "bad decimal integer literal",
    note = "decimal integer literals may only contain digits"
)]
pub struct BadDecimalIntegerLiteral {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "bad_hex_integer_literal",
    msg = "bad hexadecimal integer literal",
    note = "hexadecimal integer literals may only contain digits and case-insensitive letters A through F"
)]
pub struct BadHexIntegerLiteral {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "bad_octal_integer_literal",
    msg = "bad octal integer literal",
    note = "octal integer literals may only contain digits 0 through 7"
)]
pub struct BadOctalIntegerLiteral {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "bad_binary_integer_literal",
    msg = "bad binary integer literal",
    note = "binary integer literals may only contain 0 and 1"
)]
pub struct BadBinaryIntegerLiteral {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "misplaced_underscore_in_integer_literal",
    msg = "integer literal contains misplaced underscore",
    note = "an underscore may only appear between digits, and only one underscore is allowed consecutively",
)]
pub struct MisplacedUnderscoreInIntegerLiteral {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "integer_literal_too_large",
    msg = "integer literal is too large",
    note = "integer literals must fit in an unsigned 64-bit integer, and thus have a max size of 2^64 - 1"
)]
pub struct IntegerLiteralTooLarge {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "unterminated_string",
    msg = r#"expected terminating `"`, found {found}"#,
    help = "insert the missing terminating quote at the end of the string"
)]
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
