use core::{fmt, iter};

use tau_macros::Spanned;

use crate::{
    ast::Dump,
    hir::{Block, FunctionId, GlobalId, LocalId, Ty, Type, Typed, op},
    lexer::pool,
    source::Spanned,
};

#[derive(Spanned)]
pub enum Expr<'a> {
    If(If<'a>),
    While(&'a While<'a>),
    Block(Block<'a>),
    Logical(op::Logical, &'a [Spanned<Self>]),
    Unary(op::Unary, &'a Self),
    IntComparison(Chain<'a, op::IntComparison>),
    BoolComparison(Chain<'a, op::BoolComparison>),
    StrComparison(Chain<'a, op::StrComparison>),
    Sum(Chain<'a, op::Sum>),
    Concat(&'a [Self]),
    Product(Chain<'a, op::Product>),
    Power(&'a [Spanned<Self>]),
    Call(&'a Call<'a>),
    Local(LocalId),
    Global(GlobalId),
    Function(FunctionId),
    String(pool::Index),
    Integer(i64),
    Bool(bool),
    Error,
}

const _: () = assert!(size_of::<Expr>() <= 32);

impl fmt::Display for Dump<'_, Expr<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Expr::If(node) => Dump::new(node, self.pool).fmt(f),
            &Expr::While(node) => Dump::new(node, self.pool).fmt(f),
            Expr::Block(block) => Dump::new(block, self.pool).fmt(f),
            Expr::Logical(op, operands) => {
                write!(f, "({}", Dump::new(op, self.pool))?;

                for operand in *operands {
                    write!(f, " {}", Dump::new(operand, self.pool))?;
                }

                f.write_str(")")
            }
            Expr::Unary(op, expr) => write!(
                f,
                "({} {})",
                Dump::new(op, self.pool),
                Dump::new(*expr, self.pool)
            ),
            Expr::IntComparison(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::BoolComparison(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::StrComparison(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::Sum(chain) => Dump::new(chain, self.pool).fmt(f),
            &Expr::Concat(strings) => {
                f.write_str("(concat")?;

                for string in strings {
                    write!(f, " {}", Dump::new(string, self.pool))?;
                }

                f.write_str(")")
            }
            Expr::Product(chain) => Dump::new(chain, self.pool).fmt(f),
            &Expr::Power(operands) => {
                f.write_str("(**")?;

                for operand in operands {
                    write!(f, " {}", Dump::new(operand, self.pool))?;
                }

                f.write_str(")")
            }
            &Expr::Call(call) => Dump::new(call, self.pool).fmt(f),
            Expr::Local(id) => Dump::new(id, self.pool).fmt(f),
            Expr::Global(id) => Dump::new(id, self.pool).fmt(f),
            Expr::Function(id) => Dump::new(id, self.pool).fmt(f),
            &Expr::String(index) => write!(f, "(string {:?})", self.pool.resolve(index)),
            &Expr::Integer(value) => write!(f, "(integer {value})"),
            &Expr::Bool(value) => write!(f, "(bool {value})"),
            Expr::Error => f.write_str("(error)"),
        }
    }
}

pub struct If<'a> {
    pub branches: &'a [Branch<'a>],
    pub else_block: Option<&'a Block<'a>>,
}

impl Ty for If<'_> {
    fn ty(&self) -> Type {
        let Some(else_block) = self.else_block else {
            return Type::Unit;
        };

        self.branches
            .iter()
            .map(|branch| branch.body.ty())
            .chain(iter::once(else_block.ty()))
            .fold(Type::Never, |accumulator, ty| match (accumulator, ty) {
                (_, Type::Never) => accumulator,
                (Type::Never, _) => ty,
                (Type::Error, _) | (_, Type::Error) => Type::Error,
                _ if accumulator == ty => accumulator,
                _ => Type::Error,
            })
    }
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

pub struct Branch<'a> {
    pub cond: Spanned<Expr<'a>>,
    pub body: Block<'a>,
}

impl Ty for Branch<'_> {
    fn ty(&self) -> Type {
        self.body.ty()
    }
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

pub struct While<'a> {
    pub cond: Spanned<Expr<'a>>,
    pub body: Block<'a>,
}

impl Ty for While<'_> {
    fn ty(&self) -> Type {
        Type::Unit
    }
}

impl fmt::Display for Dump<'_, While<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(while {} {})",
            Dump::new(&self.node.cond, self.pool),
            Dump::new(&self.node.body, self.pool),
        )
    }
}

pub struct Call<'a> {
    pub callee: &'a Expr<'a>,
    pub calls: &'a [(Type, Args<'a>)],
}

impl Ty for Call<'_> {
    fn ty(&self) -> Type {
        self.calls.last().map_or(Type::Error, |&(ty, _)| ty)
    }
}

impl fmt::Display for Dump<'_, Call<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(call {}", Dump::new(self.node.callee, self.pool))?;

        for (_, call) in self.node.calls {
            write!(f, " {}", Dump::new(call, self.pool))?;
        }

        f.write_str(")")
    }
}

pub struct Args<'a>(pub &'a [Typed<Expr<'a>>]);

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
