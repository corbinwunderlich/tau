use core::{fmt, num::NonZeroU8};

use crate::{
    ast::Dump,
    lexer::pool,
    source::{self, Spanned},
};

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
        f.write_str(self.pool.resolve(&self.node.0))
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
        f.write_str(self.pool.resolve(&self.node.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Mul,
    Div,
    Mod,

    Add,
    Sub,

    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

impl fmt::Display for Dump<'_, BinOp> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.node {
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",

            BinOp::Add => "+",
            BinOp::Sub => "-",

            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Gt => ">",
            BinOp::Le => "<=",
            BinOp::Ge => ">=",
        })
    }
}

impl BinOp {
    #[must_use]
    pub const fn power(&self) -> (NonZeroU8, NonZeroU8) {
        match self {
            Self::Eq | Self::Ne | Self::Lt | Self::Gt | Self::Le | Self::Ge => {
                const { (NonZeroU8::new(1).unwrap(), NonZeroU8::new(2).unwrap()) }
            }
            Self::Add | Self::Sub => {
                const { (NonZeroU8::new(3).unwrap(), NonZeroU8::new(4).unwrap()) }
            }
            Self::Mul | Self::Div | Self::Mod => {
                const { (NonZeroU8::new(5).unwrap(), NonZeroU8::new(6).unwrap()) }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Expr<'a> {
    Ident(Ident),
    String(pool::Index),
    Integer(u64),
    Group(&'a Self),

    Binary {
        lhs: &'a Spanned<Self>,
        op: BinOp,
        rhs: &'a Spanned<Self>,
    },

    Call {
        callee: &'a Spanned<Self>,
        args: &'a [&'a Spanned<Self>],
    },
}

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

impl fmt::Display for Dump<'_, Expr<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Expr::Ident(ident) => write!(f, "(ident {})", Dump::new(ident, self.pool)),
            Expr::String(index) => write!(f, "(string {})", self.pool.resolve(index)),
            Expr::Integer(value) => write!(f, "(integer {value})"),
            Expr::Group(expr) => {
                write!(f, "(group {})", Dump::new(*expr, self.pool))
            }
            Expr::Binary { lhs, op, rhs } => {
                write!(
                    f,
                    "({} {} {})",
                    Dump::new(op, self.pool),
                    Dump::new(*lhs, self.pool),
                    Dump::new(*rhs, self.pool)
                )
            }
            Expr::Call { callee, args } => {
                write!(f, "(call {}", Dump::new(*callee, self.pool))?;

                for arg in *args {
                    write!(f, " {}", Dump::new(*arg, self.pool))?;
                }

                f.write_str(")")
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Block<'a>(pub &'a [&'a Spanned<Stmt<'a>>]);

impl<'a> From<Block<'a>> for Stmt<'a> {
    fn from(block: Block<'a>) -> Self {
        Stmt::Block(block)
    }
}

impl fmt::Display for Dump<'_, Block<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(block")?;

        for stmt in self.node.0 {
            write!(f, " {}", Dump::new(*stmt, self.pool))?;
        }

        f.write_str(")")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Stmt<'a> {
    Expr(Expr<'a>),
    Block(Block<'a>),
    VarDecl {
        ident: Spanned<Ident>,
        ty: Spanned<Type>,
        definition: Option<Spanned<Expr<'a>>>,
    },
    FunctionDecl {
        ident: Spanned<Ident>,
        params: &'a [(Spanned<Ident>, Spanned<Type>)],
        return_type: Option<Spanned<Type>>,
        body: Block<'a>,
    },
    Return(Option<Expr<'a>>),
    Assignment {
        target: &'a Spanned<Expr<'a>>,
        value: &'a Spanned<Expr<'a>>,
    },
}

impl Stmt<'_> {
    #[must_use]
    pub const fn spanned(self, span: source::Span) -> Spanned<Self> {
        Spanned(self, span)
    }
}

impl fmt::Display for Dump<'_, Stmt<'_>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Stmt::Expr(expr) => Dump::new(expr, self.pool).fmt(f),
            Stmt::Block(block) => Dump::new(block, self.pool).fmt(f),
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
                    write!(f, " = {}", Dump::new(definition, self.pool))?;
                }

                f.write_str(")")
            }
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

                write!(f, " {})", Dump::new(body, self.pool))
            }
            Stmt::Return(expr) => {
                write!(f, "(return")?;

                if let Some(expr) = expr {
                    write!(f, " {}", Dump::new(expr, self.pool))?;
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

impl<'a, T> fmt::Display for Dump<'a, Spanned<T>>
where
    Dump<'a, T>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Dump::new(&**self.node, self.pool).fmt(f)
    }
}
