use core::{fmt, ops::Deref};

use crate::{
    ast::Dump,
    hir::{FunctionId, NativeId},
    source::{self, HasSpan, Spanned},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Unit,
    Never,
    Int,
    Bool,
    Str,
    Fn(FunctionId),
    NativeFn(NativeId),
    Error,
}

impl Type {
    #[must_use]
    pub fn compatible(&self, other: Self) -> bool {
        *self == other || *self == Self::Never || *self == Self::Error || other == Self::Error
    }

    #[must_use]
    pub const fn callable(&self) -> bool {
        matches!(self, Self::Fn(_) | Self::NativeFn(_) | Self::Error)
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unit => f.write_str("Unit"),
            Self::Never => f.write_str("Never"),
            Self::Int => f.write_str("Int"),
            Self::Bool => f.write_str("Bool"),
            Self::Str => f.write_str("Str"),
            Self::Fn(_) => write!(f, "Fn"),
            Self::NativeFn(_) => write!(f, "NativeFn"),
            Self::Error => f.write_str("{Error}"),
        }
    }
}

pub trait Ty {
    fn ty(&self) -> Type;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Typed<T>(pub T, pub Type, pub source::Span);

impl<T> Deref for Typed<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> AsRef<T> for Typed<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}

impl<T> Typed<T> {
    pub fn into_inner(self) -> T {
        self.0
    }

    pub fn into_spanned(self) -> Spanned<T> {
        Spanned(self.0, self.2)
    }
}

impl<T> From<Typed<T>> for Spanned<T> {
    fn from(typed: Typed<T>) -> Self {
        typed.into_spanned()
    }
}

impl<T> Ty for Typed<T> {
    fn ty(&self) -> Type {
        self.1
    }
}

impl<T> HasSpan for Typed<T> {
    fn span(&self) -> source::Span {
        self.2
    }
}

impl<'a, T> fmt::Display for Dump<'a, Typed<T>>
where
    Dump<'a, T>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}",
            Dump::new(self.node.as_ref(), self.pool),
            self.node.ty()
        )
    }
}

impl<T> Spanned<T> {
    pub fn typed(self, ty: Type) -> Typed<T> {
        Typed(self.0, ty, self.1)
    }
}
