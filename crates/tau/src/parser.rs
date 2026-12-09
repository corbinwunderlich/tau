use alloc::rc::Rc;
use core::cell::Cell;

use bumpalo::{Bump, collections::Vec};

use crate::{
    ast::{
        Ast,
        node::{self, BinOp, UnOp},
    },
    diagnostics::{Diagnostic, DiagnosticEngine, Severity, TooManyErrors},
    lexer::{
        Lex,
        pool::{self, Pool},
        token::Token,
    },
    parser::{
        cursor::Cursor,
        diagnostics::{MAX_DEPTH, MaxDepthExceeded, UnexpectedToken},
    },
    source::Spanned,
};

mod cursor;
mod diagnostics;

type Depth = Rc<Cell<u16>>;

pub struct Parser<'arena, 'd, 'diag, L: Lex> {
    cursor: Cursor<L>,
    depth: Depth,

    arena: &'arena Bump,
    diags: &'d DiagnosticEngine<'diag>,
}

struct DepthGuard(Depth);

impl Drop for DepthGuard {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

macro_rules! check_depth {
    ($self:ident) => {
        if $self.depth.get() >= MAX_DEPTH {
            return Err($self
                .diags
                .create(MaxDepthExceeded::new_spanned($self.cursor.peek().1)));
        }

        $self.depth.set($self.depth.get() + 1);

        let _depth_guard = DepthGuard(Rc::clone(&$self.depth));
    };
}

type Result<'diag, T> = core::result::Result<T, &'diag dyn Diagnostic>;

impl<'arena, 'd, 'diag, L: Lex> Parser<'arena, 'd, 'diag, L> {
    pub fn new(lexer: L, arena: &'arena Bump, diagnostics: &'d DiagnosticEngine<'diag>) -> Self {
        Self {
            cursor: Cursor::new(lexer),
            depth: Rc::new(Cell::new(0)),

            arena,
            diags: diagnostics,
        }
    }

    #[must_use]
    pub fn parse(mut self) -> (Ast<'arena>, Pool<pool::Resolved>) {
        let mut nodes: Vec<&'arena Spanned<node::Stmt>> = Vec::new_in(self.arena);

        loop {
            if self.diags.is_fatal() || self.cursor.peek().0 == Token::Eof {
                break;
            }

            match self.parse_stmt() {
                Ok(stmt) => {
                    nodes.push(stmt);
                }
                Err(diagnostic) if diagnostic.severity() == Severity::Fatal => {
                    let _ = self.diags.emit(diagnostic);

                    break;
                }
                Err(diagnostic) => match self.diags.emit(diagnostic) {
                    Ok(()) => {}
                    Err(TooManyErrors) => break,
                },
            }
        }

        (
            Ast {
                nodes: nodes.into_bump_slice(),
            },
            self.cursor.pool(),
        )
    }

    fn expect(&mut self, expected: Token) -> Result<'diag, ()> {
        match self.cursor.next() {
            Spanned(token, _) if token == expected => Ok(()),
            Spanned(token, span) => Err(self
                .diags
                .create(UnexpectedToken::new_spanned(expected, token, span))),
        }
    }

    fn expect_ident(&mut self) -> Result<'diag, Spanned<node::Ident>> {
        match self.cursor.next() {
            Spanned(Token::Identifier(index), span) => Ok(node::Ident::new(index).spanned(span)),
            Spanned(token, span) => {
                Err(self
                    .diags
                    .create(UnexpectedToken::new_spanned("an identifier", token, span)))
            }
        }
    }

    fn expect_type(&mut self) -> Result<'diag, Spanned<node::Type>> {
        match self.cursor.next() {
            Spanned(Token::Type(index), span) => Ok(node::Type::new(index).spanned(span)),
            Spanned(token, span) => Err(self
                .diags
                .create(UnexpectedToken::new_spanned("a type", token, span))),
        }
    }

    fn parse_block(&mut self) -> Result<'diag, node::Block<'arena>> {
        self.expect(Token::LeftBrace)?;

        let mut stmts: Vec<&'arena Spanned<node::Stmt>> = Vec::new_in(self.arena);

        while !matches!(
            *self.cursor.peek(),
            Token::RightBrace | Token::Return | Token::Eof
        ) {
            match self.parse_stmt() {
                Ok(stmt) => stmts.push(stmt),
                Err(diagnostic) if diagnostic.severity() == Severity::Fatal => {
                    return Err(diagnostic);
                }
                Err(diagnostic) => {
                    if self.diags.emit(diagnostic).is_ok() {
                        continue;
                    }

                    self.cursor.skip_to(Token::RightBrace);

                    break;
                }
            }
        }

        let stmts = stmts.into_bump_slice();

        let ret = if *self.cursor.peek() == Token::Return {
            match self.parse_return() {
                Ok(ret) => {
                    self.cursor.skip_while(|token| token == Token::Semicolon);

                    Some(ret)
                }
                Err(diagnostic) if diagnostic.severity() == Severity::Fatal => {
                    return Err(diagnostic);
                }
                Err(diagnostic) => {
                    if self.diags.emit(diagnostic).is_err() {
                        return Err(diagnostic);
                    }

                    self.cursor.synchronize();

                    None
                }
            }
        } else {
            None
        };

        self.expect(Token::RightBrace)?;

        Ok(node::Block { stmts, ret })
    }

    fn parse_return(&mut self) -> Result<'diag, node::Return<'arena>> {
        self.expect(Token::Return)?;

        Ok(node::Return(match *self.cursor.peek() {
            Token::Semicolon | Token::RightBrace => None,
            _ => {
                let value = self.arena.alloc(self.parse_value()?);

                Some(value)
            }
        }))
    }

    fn parse_if(&mut self) -> Result<'diag, node::If<'arena>> {
        self.expect(Token::If)?;

        let mut branches: Vec<node::Branch<'arena>> = Vec::new_in(self.arena);

        branches.push(self.parse_branch()?);

        let mut else_block = None;

        while *self.cursor.peek() == Token::Else {
            self.cursor.next();

            if *self.cursor.peek() == Token::LeftBrace {
                else_block = Some(&*self.arena.alloc(self.parse_block()?));

                break;
            }

            self.expect(Token::If)?;

            branches.push(self.parse_branch()?);
        }

        let branches = branches.into_bump_slice();

        Ok(node::If {
            branches,
            else_block,
        })
    }

    fn parse_branch(&mut self) -> Result<'diag, node::Branch<'arena>> {
        let cond = self
            .parse_expr()
            .inspect_err(|_| self.cursor.skip_past(Token::RightBrace))?;

        let body = self.parse_block()?;

        Ok(node::Branch { cond, body })
    }

    fn parse_stmt(&mut self) -> Result<'diag, &'arena Spanned<node::Stmt<'arena>>> {
        check_depth!(self);

        let Spanned(token, start) = self.cursor.peek();

        let stmt: Result<'diag, &'arena Spanned<node::Stmt<'arena>>> = match token {
            Token::Semicolon => {
                self.cursor.next();

                Ok(node::Stmt::Empty)
            }
            Token::LeftBrace => self.parse_block().map(Into::into),
            Token::If => self.parse_if().map(Into::into),
            Token::Func => self
                .parse_function_decl()
                .inspect_err(|_| self.cursor.synchronize()),
            Token::Var => self
                .parse_var_decl()
                .inspect_err(|_| self.cursor.synchronize()),
            _ => {
                let expr = match self.parse_expr() {
                    Ok(expr) => expr,
                    Err(err) => {
                        self.cursor.synchronize();

                        return Err(err);
                    }
                };

                match *self.cursor.peek() {
                    Token::Equals => self
                        .parse_assignment(self.arena.alloc(expr))
                        .inspect_err(|_| self.cursor.synchronize()),
                    _ => Ok(expr.into_inner().into()),
                }
            }
        }
        .map(|stmt| &*self.arena.alloc(stmt.spanned(self.cursor.span_from(start))));

        stmt
    }

    fn parse_function_decl(&mut self) -> Result<'diag, node::Stmt<'arena>> {
        self.expect(Token::Func)?;

        let ident = self.expect_ident()?;

        self.expect(Token::LeftParen)?;

        let mut params: Vec<(Spanned<node::Ident>, Spanned<node::Type>)> = Vec::new_in(self.arena);

        if *self.cursor.peek() != Token::RightParen {
            let param_ident = self.expect_ident()?;
            let param_type = self.expect_type()?;

            params.push((param_ident, param_type));

            loop {
                if *self.cursor.peek() != Token::Comma {
                    break;
                }

                self.cursor.next();

                let param_ident = self.expect_ident()?;
                let param_type = self.expect_type()?;

                params.push((param_ident, param_type));
            }
        }

        self.expect(Token::RightParen)?;

        let params = params.into_bump_slice();

        let return_type = match self.cursor.peek() {
            Spanned(Token::Type(index), span) => {
                self.cursor.next();

                Some(node::Type::new(index).spanned(span))
            }
            _ => None,
        };

        let body = self.arena.alloc(self.parse_block()?);

        Ok(node::Stmt::FunctionDecl {
            ident,
            params,
            return_type,
            body,
        })
    }

    fn parse_var_decl(&mut self) -> Result<'diag, node::Stmt<'arena>> {
        self.expect(Token::Var)?;

        let ident = self.expect_ident()?;
        let ty = self.expect_type()?;

        let definition = match *self.cursor.peek() {
            Token::Equals => {
                self.cursor.next();

                Some(&*self.arena.alloc(self.parse_value()?))
            }
            _ => None,
        };

        Ok(node::Stmt::VarDecl {
            ident,
            ty,
            definition,
        })
    }

    fn parse_assignment(
        &mut self,
        target: &'arena Spanned<node::Expr<'arena>>,
    ) -> Result<'diag, node::Stmt<'arena>> {
        self.expect(Token::Equals)?;

        let value = self.parse_value()?;

        Ok(node::Stmt::Assignment {
            target,
            value: self.arena.alloc(value),
        })
    }

    fn parse_value(&mut self) -> Result<'diag, node::Value<'arena>> {
        match *self.cursor.peek() {
            Token::If => self.parse_if().map(Into::into),
            _ => self.parse_expr().map(Into::into),
        }
    }

    fn parse_expr(&mut self) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        self.parse_binary_expr(0)
    }

    fn parse_binary_expr(&mut self, min_power: u8) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        let start = self.cursor.peek().span();

        let mut lhs = self.parse_unary()?;

        loop {
            let op = match *self.cursor.peek() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                Token::Asterisk => BinOp::Mul,
                Token::ForwardSlash => BinOp::Div,
                Token::Percent => BinOp::Mod,

                Token::DoubleEquals => BinOp::Eq,
                Token::NotEquals => BinOp::Ne,
                Token::LessThan => BinOp::Lt,
                Token::GreaterThan => BinOp::Gt,
                Token::LessThanEquals => BinOp::Le,
                Token::GreaterThanEquals => BinOp::Ge,
                _ => break,
            };

            let (left_power, right_power) = op.power();

            if left_power.get() < min_power {
                break;
            }

            self.cursor.next();

            let rhs = self.parse_binary_expr(right_power.get())?;

            lhs = node::Expr::Binary {
                lhs: self.arena.alloc(lhs),
                op,
                rhs: self.arena.alloc(rhs),
            }
            .spanned(self.cursor.span_from(start));
        }

        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        check_depth!(self);

        let op = match *self.cursor.peek() {
            Token::Minus => UnOp::Neg,
            Token::ExclamationMark => UnOp::Not,
            _ => return self.parse_factor(),
        };

        let start = self.cursor.next().span();

        let expr = self
            .parse_unary()
            .map(|expr| self.arena.alloc(expr.into_inner()))?;

        Ok(node::Expr::Unary { op, expr }.spanned(self.cursor.span_from(start)))
    }

    fn parse_factor(&mut self) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        let start = self.cursor.peek().span();

        let mut expr = self.parse_primary()?;

        while *self.cursor.peek() == Token::LeftParen {
            self.cursor.next();

            let mut args: Vec<&'arena Spanned<node::Expr>> = Vec::new_in(self.arena);

            if *self.cursor.peek() != Token::RightParen {
                let arg = self.parse_expr()?;
                args.push(self.arena.alloc(arg));

                while *self.cursor.peek() == Token::Comma {
                    self.cursor.next();

                    let arg = self.parse_expr()?;
                    args.push(self.arena.alloc(arg));
                }
            }

            let args = args.into_bump_slice();

            self.expect(Token::RightParen)?;

            expr = node::Expr::Call {
                callee: self.arena.alloc(expr),
                args,
            }
            .spanned(self.cursor.span_from(start));
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        let Spanned(token, start) = self.cursor.next();

        let primary = match token {
            Token::Identifier(index) => node::Ident::new(index).into(),
            Token::String(index) => node::Expr::String(index),
            Token::Integer(value) => node::Expr::Integer(value),
            Token::True => node::Expr::Bool(true),
            Token::False => node::Expr::Bool(false),
            Token::LeftParen => {
                let expr = self.parse_expr()?;

                self.expect(Token::RightParen)?;

                node::Expr::Group(self.arena.alloc(expr))
            }
            token => {
                return Err(self.diags.create(UnexpectedToken::new_spanned(
                    "expression",
                    token,
                    start,
                )));
            }
        }
        .spanned(self.cursor.span_from(start));

        Ok(primary)
    }
}
