use core::fmt;

use crate::{
    ast::Dump,
    lexer::pool,
    source::{self, Spanned},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Block<'a> {
    pub stmts: &'a [&'a Spanned<Stmt<'a>>],
    pub ret: Option<Return<'a>>,
}

impl<'a> From<Block<'a>> for Stmt<'a> {
    fn from(block: Block<'a>) -> Self {
        Stmt::Block(block)
    }
}

impl fmt::Display for Dump<'_, Block<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(block")?;

        for stmt in self.node.stmts {
            write!(f, " {}", Dump::new(*stmt, self.pool))?;
        }

        if let Some(ret) = &self.node.ret {
            write!(f, " {}", Dump::new(ret, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Return<'a>(pub Option<&'a Value<'a>>);

impl fmt::Display for Dump<'_, Return<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(return")?;

        if let Some(expr) = self.node.0 {
            write!(f, " {}", Dump::new(expr, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct If<'a> {
    pub branches: &'a [Branch<'a>],
    pub else_block: Option<&'a Block<'a>>,
}

impl<'a> From<If<'a>> for Stmt<'a> {
    fn from(stmt: If<'a>) -> Self {
        Stmt::If(stmt)
    }
}

impl<'a> From<If<'a>> for Value<'a> {
    fn from(value: If<'a>) -> Self {
        Value::If(value)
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

#[derive(Debug, PartialEq, Eq)]
pub struct Branch<'a> {
    pub cond: Spanned<Expr<'a>>,
    pub body: Block<'a>,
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

#[derive(Debug, PartialEq, Eq)]
pub enum Stmt<'a> {
    Empty,
    Block(Block<'a>),
    If(If<'a>),
    While {
        cond: &'a Spanned<Expr<'a>>,
        body: Block<'a>,
    },
    FunctionDecl {
        ident: Spanned<Ident>,
        params: &'a [(Spanned<Ident>, Spanned<Type>)],
        return_type: Option<Spanned<Type>>,
        body: &'a Block<'a>,
    },
    VarDecl {
        ident: Spanned<Ident>,
        ty: Spanned<Type>,
        definition: Option<&'a Value<'a>>,
    },
    Assignment {
        target: &'a Spanned<Expr<'a>>,
        value: &'a Value<'a>,
    },
    Expr(Expr<'a>),
}

const _: () = assert!(size_of::<Stmt>() <= 56);

impl Stmt<'_> {
    #[must_use]
    pub const fn spanned(self, span: source::Span) -> Spanned<Self> {
        Spanned(self, span)
    }
}

impl fmt::Display for Dump<'_, Stmt<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Stmt::Empty => f.write_str("(empty)"),
            Stmt::Block(block) => Dump::new(block, self.pool).fmt(f),
            Stmt::If(branch) => Dump::new(branch, self.pool).fmt(f),
            Stmt::While { cond, body } => write!(
                f,
                "(while {} {})",
                Dump::new(*cond, self.pool),
                Dump::new(body, self.pool)
            ),
            Stmt::Expr(expr) => Dump::new(expr, self.pool).fmt(f),
            Stmt::FunctionDecl {
                ident,
                params,
                return_type,
                body,
            } => {
                write!(f, "(func {}", Dump::new(ident, self.pool))?;

                for (ident, ty) in *params {
                    write!(
                        f,
                        " ({} {})",
                        Dump::new(ident, self.pool),
                        Dump::new(ty, self.pool)
                    )?;
                }

                if let Some(ty) = return_type {
                    write!(f, " {}", Dump::new(ty, self.pool))?;
                }

                write!(f, " {})", Dump::new(*body, self.pool))
            }
            Stmt::VarDecl {
                ident,
                ty,
                definition,
            } => {
                write!(
                    f,
                    "(var {} {}",
                    Dump::new(&**ident, self.pool),
                    Dump::new(&**ty, self.pool)
                )?;

                if let Some(definition) = definition {
                    write!(f, " = {}", Dump::new(*definition, self.pool))?;
                }

                f.write_str(")")
            }
            Stmt::Assignment { target, value } => {
                write!(
                    f,
                    "(assign {} = {})",
                    Dump::new(*target, self.pool),
                    Dump::new(*value, self.pool)
                )
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Value<'a> {
    Expr(Spanned<Expr<'a>>),
    If(If<'a>),
}

impl fmt::Display for Dump<'_, Value<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Value::Expr(expr) => Dump::new(expr, self.pool).fmt(f),
            Value::If(branch) => Dump::new(branch, self.pool).fmt(f),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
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

#[derive(Debug, PartialEq, Eq)]
pub enum Expr<'a> {
    Logical(LogicalOp, &'a [Spanned<Self>]),
    Not(&'a Self),
    Comparison(Chain<'a, CmpOp>),
    Sum(Chain<'a, SumOp>),
    Product(Chain<'a, ProductOp>),
    Negation(&'a Self),
    Power(&'a [Spanned<Self>]),

    Call {
        callee: &'a Spanned<Self>,
        calls: &'a [Call<'a>],
    },

    Ident(Ident),
    String(pool::Index),
    Integer(u64),
    Bool(bool),
}

const _: () = assert!(size_of::<Expr>() <= 32);

impl Expr<'_> {
    #[must_use]
    pub const fn spanned(self, span: source::Span) -> Spanned<Self> {
        Spanned(self, span)
    }
}

impl<'a> From<Expr<'a>> for Stmt<'a> {
    fn from(expr: Expr<'a>) -> Self {
        Stmt::Expr(expr)
    }
}

impl<'a> From<Spanned<Expr<'a>>> for Value<'a> {
    fn from(expr: Spanned<Expr<'a>>) -> Self {
        Value::Expr(expr)
    }
}

impl fmt::Display for Dump<'_, Expr<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Expr::Logical(op, operands) => {
                write!(f, "({}", Dump::new(op, self.pool))?;

                for operand in *operands {
                    write!(f, " {}", Dump::new(operand, self.pool))?;
                }

                f.write_str(")")
            }
            Expr::Not(expr) => {
                write!(f, "(not {})", Dump::new(*expr, self.pool))
            }
            Expr::Comparison(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::Sum(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::Product(chain) => Dump::new(chain, self.pool).fmt(f),
            Expr::Negation(expr) => {
                write!(f, "(negate {})", Dump::new(*expr, self.pool))
            }
            Expr::Power(operands) => {
                f.write_str("(**")?;

                for operand in *operands {
                    write!(f, " {}", Dump::new(operand, self.pool))?;
                }

                f.write_str(")")
            }
            Expr::Call { callee, calls } => {
                write!(f, "(call {}", Dump::new(*callee, self.pool))?;

                for call in *calls {
                    write!(f, " {}", Dump::new(call, self.pool))?;
                }

                f.write_str(")")
            }
            Expr::Ident(ident) => write!(f, "(ident {})", Dump::new(ident, self.pool)),
            Expr::String(index) => write!(f, r"(string {:?})", self.pool.resolve(*index)),
            Expr::Integer(value) => write!(f, "(integer {value})"),
            Expr::Bool(value) => write!(f, "(bool {value})"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Call<'a> {
    pub args: &'a [Spanned<Expr<'a>>],
}

impl fmt::Display for Dump<'_, Call<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;

        let mut args = self.node.args.iter();

        if let Some(arg) = args.next() {
            Dump::new(arg, self.pool).fmt(f)?;
        }

        for arg in args {
            write!(f, ", {}", Dump::new(arg, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOp {
    And,
    Or,
}

impl fmt::Display for Dump<'_, LogicalOp> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            LogicalOp::And => "and",
            LogicalOp::Or => "or",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

impl fmt::Display for Dump<'_, CmpOp> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            CmpOp::Eq => "==",
            CmpOp::Ne => "!=",
            CmpOp::Lt => "<",
            CmpOp::Gt => ">",
            CmpOp::Le => "<=",
            CmpOp::Ge => ">=",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SumOp {
    Add,
    Sub,
}

impl fmt::Display for Dump<'_, SumOp> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            SumOp::Add => "+",
            SumOp::Sub => "-",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductOp {
    Mul,
    Div,
    Mod,
}

impl fmt::Display for Dump<'_, ProductOp> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            ProductOp::Mul => "*",
            ProductOp::Div => "/",
            ProductOp::Mod => "%",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ident(pool::Index);

impl Ident {
    #[must_use]
    pub const fn new(index: pool::Index) -> Self {
        Self(index)
    }

    #[must_use]
    pub const fn spanned(self, span: source::Span) -> Spanned<Self> {
        Spanned(self, span)
    }
}

impl From<Ident> for Expr<'_> {
    fn from(ident: Ident) -> Self {
        Expr::Ident(ident)
    }
}

impl fmt::Display for Dump<'_, Ident> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.pool.resolve(self.node.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Type(pool::Index);

impl Type {
    #[must_use]
    pub const fn new(index: pool::Index) -> Self {
        Self(index)
    }

    #[must_use]
    pub const fn spanned(self, span: source::Span) -> Spanned<Self> {
        Spanned(self, span)
    }
}

impl fmt::Display for Dump<'_, Type> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.pool.resolve(self.node.0))
    }
}

impl<'a, T> fmt::Display for Dump<'a, Spanned<T>>
where
    Dump<'a, T>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Dump::new(&**self.node, self.pool).fmt(f)
    }
}
