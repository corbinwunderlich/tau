use core::fmt;

use tau_macros::Spanned;

use crate::{
    ast::Dump,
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
            Self::Var(var) => var.ty(),
            Self::Assign(assign) => assign.ty(),
            Self::Expr(expr) => expr.ty(),
        }
    }
}

impl fmt::Display for Dump<'_, Stmt<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Stmt::Var(var) => Dump::new(var, self.pool).fmt(f),
            Stmt::Assign(assign) => Dump::new(assign, self.pool).fmt(f),
            &Stmt::Expr(expr) => Dump::new(expr, self.pool).fmt(f),
        }
    }
}

pub struct VarDecl<'a> {
    pub id: LocalId,
    pub init: Option<&'a Typed<Expr<'a>>>,
}

impl Ty for VarDecl<'_> {
    fn ty(&self) -> Type {
        Type::Unit
    }
}

impl fmt::Display for Dump<'_, VarDecl<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(var {}", Dump::new(&self.node.id, self.pool))?;

        if let Some(init) = self.node.init {
            write!(f, " = {}", Dump::new(init, self.pool))?;
        }

        f.write_str(")")
    }
}

pub struct Assign<'a> {
    pub target: Spanned<Location>,
    pub value: &'a Typed<Expr<'a>>,
}

impl Ty for Assign<'_> {
    fn ty(&self) -> Type {
        Type::Unit
    }
}

impl fmt::Display for Dump<'_, Assign<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(assign {} = {})",
            Dump::new(&self.node.target, self.pool),
            Dump::new(self.node.value, self.pool)
        )
    }
}

#[derive(Spanned)]
pub enum Location {
    Local(LocalId),
    Global(GlobalId),
    Error,
}

impl fmt::Display for Dump<'_, Location> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Location::Local(id) => Dump::new(id, self.pool).fmt(f),
            Location::Global(id) => Dump::new(id, self.pool).fmt(f),
            Location::Error => f.write_str("(error)"),
        }
    }
}
