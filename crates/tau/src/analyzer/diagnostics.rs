use tau_macros::Diagnostic;

use crate::{hir, lexer::pool, source};

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "cannot_shadow_in_same_scope",
    msg = "variable `{name}` is declared more than once in this scope",
    note = "variables cannot be shadowed in the same scope"
)]
pub struct CannotShadowInSameScope {
    span: source::Span,

    name: pool::Index,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "global_var_must_be_initialized",
    msg = "global variable `{name}` must be initialized",
    note = "global variables cannot be left uninitialized"
)]
pub struct GlobalVarMustBeInitialized {
    span: source::Span,

    name: pool::Index,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "duplicate_function_name",
    msg = "function `{name}` is declared more than once",
)]
pub struct DuplicateFunctionName {
    span: source::Span,

    name: pool::Index,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "unknown_type",
    msg = "unknown type `{name}`",
)]
pub struct UnknownType {
    span: source::Span,

    name: pool::Index,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "unexpected_type",
    msg = "expected type {expected}, found {found}",
)]
pub struct UnexpectedType {
    span: source::Span,

    expected: hir::Type,
    found: hir::Type,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "value_is_not_assignable",
    msg = "values cannot be assigned to type `{ty}`",
)]
pub struct ValueIsNotAssignable {
    span: source::Span,

    ty: hir::Type,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "invalid_assignment",
    msg = "invalid assignment",
)]
pub struct InvalidAssignment {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "non_callable_type",
    msg = "type `{ty}` is not callable",
)]
pub struct NonCallableType {
    span: source::Span,

    ty: hir::Type,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "wrong_number_of_args",
    msg = "expected {expected} arguments, found {found} arguments",
)]
pub struct WrongNumberOfArgs {
    span: source::Span,

    expected: usize,
    found: usize,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "cannot_compare_type",
    msg = "type `{ty}` cannot be compared",
)]
pub struct CannotCompareType {
    span: source::Span,

    ty: hir::Type,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "cannot_use_relational_ops_here",
    msg = "relational operators such as `<` and `>=` cannot be used here",
    note = "only equality operators such as `==` and `!=` can be used here"
)]
pub struct CannotUseRelationalOperatorsHere {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "strings_cannot_be_subtracted",
    msg = "strings cannot be subtracted from each other",
    note = "strings can only be concatenated (added) together"
)]
pub struct StringsCannotBeSubtracted {
    span: source::Span,
}

#[derive(Diagnostic)]
#[diag(
    severity = Error,
    code = "undeclared_variable",
    msg = "variable `{name}` has not been declared",
)]
pub struct UndeclaredVariable {
    span: source::Span,

    name: pool::Index,
}
