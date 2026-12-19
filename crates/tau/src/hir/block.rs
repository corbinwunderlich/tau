use crate::{
    hir::{Expr, Stmt, Ty, Type, Typed},
    source::Spanned,
};

pub struct Block<'a> {
    pub stmts: &'a [Spanned<Stmt<'a>>],
    pub ret: Option<Return<'a>>,
}

impl Ty for Block<'_> {
    fn ty(&self) -> Type {
        if self.ret.is_some() {
            return Type::Never;
        }

        self.stmts.last().map_or(Type::Unit, |stmt| stmt.ty())
    }
}

pub struct Return<'a> {
    pub value: Option<&'a Typed<Expr<'a>>>,
}
