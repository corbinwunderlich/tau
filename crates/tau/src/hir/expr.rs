use tau_macros::Spanned;

use crate::{
    hir::{Block, FunctionId, GlobalId, LocalId, op},
    lexer::pool,
    source::Spanned,
};

#[derive(Spanned)]
pub enum Expr<'a> {
    If(If<'a>),
    While(&'a While<'a>),
    Block(Block<'a>),
    Logical(op::Logical, &'a [Spanned<Self>]),
    Not(&'a Self),
    Negation(&'a Self),
    Comparison(Chain<'a, op::Comparison>),
    Sum(Chain<'a, op::Sum>),
    Concat(&'a [Self]),
    Product(Chain<'a, op::Product>),
    Power(&'a [Spanned<Self>]),
    Call(Call<'a>),
    Local(LocalId),
    Global(GlobalId),
    Function(FunctionId),
    String(pool::Index),
    Integer(u64),
    Bool(bool),
    Error,
}

const _: () = assert!(size_of::<Expr>() <= 32);

pub struct If<'a> {
    pub branches: &'a [Branch<'a>],
    pub else_block: Option<&'a Block<'a>>,
}

pub struct Branch<'a> {
    pub cond: Spanned<Expr<'a>>,
    pub body: Block<'a>,
}

pub struct While<'a> {
    pub cond: Spanned<Expr<'a>>,
    pub body: Block<'a>,
}

pub struct Call<'a> {
    pub callee: &'a Expr<'a>,
    pub calls: &'a [Args<'a>],
}

pub struct Args<'a>(pub &'a [Spanned<Expr<'a>>]);

pub struct Chain<'a, Op> {
    pub first: &'a Spanned<Expr<'a>>,
    pub rest: &'a [(Op, Spanned<Expr<'a>>)],
}
