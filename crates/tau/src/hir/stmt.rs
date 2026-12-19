use tau_macros::Spanned;

use crate::{
    hir::{Expr, GlobalId, LocalId, Ty, Type, Typed},
    source::Spanned,
};

#[derive(Spanned)]
pub enum Stmt<'a> {
    Var(VarDecl<'a>),
    Assign(Assign<'a>),
    Expr(&'a Typed<Expr<'a>>),
}

const _: () = assert!(size_of::<Stmt>() <= 32);

impl Ty for Stmt<'_> {
    fn ty(&self) -> Type {
        match self {
            Self::Var(_) | Self::Assign(_) => Type::Unit,
            Self::Expr(expr) => expr.ty(),
        }
    }
}

pub struct VarDecl<'a> {
    pub id: LocalId,
    pub init: Option<&'a Typed<Expr<'a>>>,
}

pub struct Assign<'a> {
    pub target: Spanned<Location>,
    pub value: &'a Typed<Expr<'a>>,
}

#[derive(Spanned)]
pub enum Location {
    Local(LocalId),
    Global(GlobalId),
    Error,
}
