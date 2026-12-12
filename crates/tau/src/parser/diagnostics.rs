use core::fmt;

use tau_macros::Diagnostic;

use crate::source;

#[derive(Diagnostic)]
#[diag(severity = Error, code = "unexpected_token", msg = "expected {expected}, found {found}")]
pub struct UnexpectedToken<Expected: fmt::Display + 'static, Found: fmt::Display + 'static> {
    span: source::Span,

    expected: Expected,
    found: Found,
}

pub const MAX_DEPTH: u16 = 128;

#[derive(Diagnostic)]
#[diag(severity = Fatal, code = "max_depth_exceeded", msg = "syntax depth exceeded maximum of {MAX_DEPTH}")]
pub struct MaxDepthExceeded {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "cannot_mix_and_or",
    msg = "`and` and `or` cannot be mixed",
    note = "in most languages, this is permitted; however, it is unclear whether you want `and` or `or` to bind tighter",
    help = "wrap one in parenthesis, such as (a or b) and c"
)]
pub struct CannotMixAndOr {
    span: source::Span,

    #[label("`and` written here")]
    and_span: source::Span,
    #[label("`or` written here")]
    or_span: source::Span,
}
