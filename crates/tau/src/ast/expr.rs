use core::fmt;

use tau_macros::Spanned;

use crate::{
    ast::{Block, Dump, Ident, op},
    lexer::pool,
    source::Spanned,
};

#[derive(Debug, PartialEq, Eq, Spanned)]
pub enum Expr<'a> {
    If(If<'a>),
    While(While<'a>),
    Block(Block<'a>),
    Logical(op::Logical, &'a [Spanned<Self>]),
    Not(&'a Spanned<Self>),
    Comparison(Chain<'a, op::Comparison>),
    Sum(Chain<'a, op::Sum>),
    Product(Chain<'a, op::Product>),
    Negation(&'a Spanned<Self>),
    Power(&'a [Spanned<Self>]),
    Call(Call<'a>),
    Ident(Ident),
    String(pool::Index),
    Integer(i64),
    Bool(bool),
}

const _: () = assert!(size_of::<Expr>() <= 32);

impl fmt::Display for Dump<'_, Expr<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Expr::If(node) => Dump::new(node, self.pool).fmt(f),
            Expr::While(node) => Dump::new(node, self.pool).fmt(f),
            Expr::Block(block) => Dump::new(block, self.pool).fmt(f),
            Expr::Logical(op, operands) => {
                write!(f, "({}", Dump::new(op, self.pool))?;

                for operand in *operands {
                    write!(f, " {}", Dump::new(operand, self.pool))?;
                }

                f.write_str(")")
            }
            &Expr::Not(expr) => {
                write!(f, "(not {})", Dump::new(expr, self.pool))
            }
            Expr::Comparison(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::Sum(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::Product(chain) => Dump::new(chain, self.pool).fmt(f),
            &Expr::Negation(expr) => {
                write!(f, "(negate {})", Dump::new(expr, self.pool))
            }
            &Expr::Power(operands) => {
                f.write_str("(**")?;

                for operand in operands {
                    write!(f, " {}", Dump::new(operand, self.pool))?;
                }

                f.write_str(")")
            }
            Expr::Call(node) => Dump::new(node, self.pool).fmt(f),
            Expr::Ident(ident) => write!(f, "(ident {})", Dump::new(ident, self.pool)),
            &Expr::String(index) => write!(f, "(string {:?})", self.pool.resolve(index)),
            Expr::Integer(value) => write!(f, "(integer {value})"),
            Expr::Bool(value) => write!(f, "(bool {value})"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct If<'a> {
    pub branches: &'a [Branch<'a>],
    pub else_block: Option<&'a Spanned<Block<'a>>>,
}

impl fmt::Display for Dump<'_, If<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(if")?;

        let mut branches = self.node.branches.iter();

        if let Some(branch) = branches.next() {
            write!(f, " {}", Dump::new(branch, self.pool))?;
        }

        branches.try_for_each(|branch| write!(f, " {}", Dump::new(branch, self.pool)))?;

        if let Some(else_block) = self.node.else_block {
            write!(f, " else {}", Dump::new(else_block, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct Branch<'a> {
    pub cond: Spanned<Expr<'a>>,
    pub body: Spanned<Block<'a>>,
}

impl fmt::Display for Dump<'_, Branch<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(branch if {} then {})",
            Dump::new(&self.node.cond, self.pool),
            Dump::new(&self.node.body, self.pool)
        )
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct While<'a> {
    pub cond: &'a Spanned<Expr<'a>>,
    pub body: &'a Block<'a>,
}

impl fmt::Display for Dump<'_, While<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(while {} {})",
            Dump::new(self.node.cond, self.pool),
            Dump::new(self.node.body, self.pool)
        )
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct Chain<'a, Op> {
    pub first: &'a Spanned<Expr<'a>>,
    pub rest: &'a [(Op, Spanned<Expr<'a>>)],
}

impl<'a, Op> fmt::Display for Dump<'a, Chain<'a, Op>>
where
    Dump<'a, Op>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (op, _) in self.node.rest.iter().rev() {
            write!(f, "({} ", Dump::new(op, self.pool))?;
        }

        Dump::new(self.node.first, self.pool).fmt(f)?;

        for (_, expr) in self.node.rest {
            f.write_str(" ")?;
            Dump::new(expr, self.pool).fmt(f)?;
            f.write_str(")")?;
        }

        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct Call<'a> {
    pub callee: &'a Spanned<Expr<'a>>,
    pub calls: &'a [Args<'a>],
}

impl fmt::Display for Dump<'_, Call<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(call {}", Dump::new(self.node.callee, self.pool))?;

        for call in self.node.calls {
            write!(f, " {}", Dump::new(call, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, PartialEq, Eq, Spanned)]
pub struct Args<'a>(pub &'a [Spanned<Expr<'a>>]);

impl fmt::Display for Dump<'_, Args<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;

        let mut args = self.node.0.iter();

        if let Some(arg) = args.next() {
            Dump::new(arg, self.pool).fmt(f)?;
        }

        for arg in args {
            write!(f, ", {}", Dump::new(arg, self.pool))?;
        }

        f.write_str(")")
    }
}
