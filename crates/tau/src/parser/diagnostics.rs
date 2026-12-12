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
    help = "wrap one in parentheses, such as (a or b) and c"
)]
pub struct CannotMixAndOr {
    span: source::Span,

    #[label("`and` written here")]
    and_span: source::Span,
    #[label("`or` written here")]
    or_span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "cannot_have_two_nots",
    msg = "`not` is pointlessly applied twice",
    note = "in some languages, this is permitted; however, it is redundant and hard to reason about",
    help = "remove the two redundant `not` keywords, leaving just the expression"
)]
pub struct CannotHaveTwoNots {
    span: source::Span,

    #[label("first `not` written here")]
    first_not_span: source::Span,
    #[label("second `not` written here")]
    second_not_span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "cannot_negate_twice",
    msg = "the negation operator (`-`) is pointlessly applied twice",
    note = "in some languages, this is permitted; however, it is redundant and hard to reason about",
    help = "remove the two redundant negation operators, leaving just the expression"
)]
pub struct CannotNegateTwice {
    span: source::Span,

    #[label("first negation written here")]
    first_negation_span: source::Span,
    #[label("second negation written here")]
    second_negation_span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "cannot_negate_inside_exponentiation",
    msg = "negation inside exponentiation is not allowed without parenthesis",
    note = "in most languages, this is permitted; however, it is unclear whether you want exponentiation or negation to bind tighter",
    help = "wrap it in parentheses, such as -(a ** b), (-a) ** b, or a ** (-b)"
)]
pub struct CannotNegateInsideExponentiation {
    span: source::Span,

    #[label("negation used here")]
    negation_span: source::Span,
    #[label("exponentiation operator used here")]
    exponentiation_span: source::Span,
}
