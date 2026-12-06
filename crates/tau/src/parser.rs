use alloc::rc::Rc;
use core::cell::Cell;

use bumpalo::{Bump, collections::Vec};

use crate::{
    ast::{
        Ast,
        node::{self, BinOp},
    },
    diagnostics::{Diagnostic, DiagnosticEngine, Severity, TooManyErrors},
    lexer::token::{Token, TokenStream},
    parser::{
        cursor::Cursor,
        diagnostics::{MAX_DEPTH, MaxDepthExceeded, OneOf, UnexpectedToken},
    },
    source::{self, Spanned},
};

mod cursor;
mod diagnostics;

type Depth = Rc<Cell<u16>>;

pub struct Parser<'arena, 'd, 'diag> {
    cursor: Cursor,
    depth: Depth,

    arena: &'arena Bump,
    diags: &'d mut DiagnosticEngine<'diag>,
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

impl<'arena, 'd, 'diag> Parser<'arena, 'd, 'diag> {
    pub fn new(
        tokens: TokenStream,
        arena: &'arena Bump,
        diagnostics: &'d mut DiagnosticEngine<'diag>,
    ) -> Self {
        Self {
            cursor: Cursor::new(tokens),
            depth: Rc::new(Cell::new(0)),

            arena,
            diags: diagnostics,
        }
    }

    #[must_use]
    pub fn parse(mut self) -> Ast<'arena> {
        let mut nodes: Vec<&'arena Spanned<node::Stmt>> = Vec::new_in(self.arena);

        loop {
            if self.cursor.peek().0 == Token::Eof {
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

        Ast {
            nodes: nodes.into_bump_slice(),
        }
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
                    .create(UnexpectedToken::new_spanned("identifier", token, span)))
            }
        }
    }

    fn expect_type(&mut self) -> Result<'diag, Spanned<node::Type>> {
        match self.cursor.next() {
            Spanned(Token::Type(index), span) => Ok(node::Type::new(index).spanned(span)),
            Spanned(token, span) => Err(self
                .diags
                .create(UnexpectedToken::new_spanned("type", token, span))),
        }
    }

    fn parse_stmt(&mut self) -> Result<'diag, &'arena Spanned<node::Stmt<'arena>>> {
        check_depth!(self);

        let Spanned(token, start) = self.cursor.peek();

        let stmt: Result<'diag, &'arena Spanned<node::Stmt<'arena>>> = match token {
            Token::LeftBrace => self.parse_block().map(Into::into),
            Token::Func => self
                .parse_function_decl()
                .inspect_err(|_| self.cursor.skip_past(Token::RightBrace)),
            Token::Var => self
                .parse_var_decl()
                .inspect_err(|_| self.cursor.skip_past(Token::Semicolon)),
            Token::Return => self
                .parse_return()
                .inspect_err(|_| self.cursor.skip_past(Token::Semicolon)),
            _ => 'arm: {
                let expr = match self.parse_expr() {
                    Ok(expr) => expr,
                    Err(err) => {
                        self.cursor.skip_past(Token::Semicolon);

                        break 'arm Err(err);
                    }
                };

                match self.cursor.peek() {
                    Spanned(Token::Equals, _) => self
                        .parse_assignment(self.arena.alloc(expr))
                        .inspect_err(|_| self.cursor.skip_past(Token::Semicolon)),
                    Spanned(Token::Semicolon, _) => {
                        self.cursor.next();

                        Ok(expr.into_inner().into())
                    }
                    Spanned(token, span) => Err(self.diags.create(UnexpectedToken::new_spanned(
                        OneOf::new([Token::Equals, Token::Semicolon]),
                        token,
                        span,
                    )) as &dyn Diagnostic),
                }
            }
        }
        .map(|stmt| {
            let end = self.cursor.peek().span();

            &*self
                .arena
                .alloc(stmt.spanned(source::Span::between(start, end)))
        });

        if stmt.is_err() {
            self.cursor.skip_past(Token::Semicolon);
        }

        stmt
    }

    fn parse_block(&mut self) -> Result<'diag, node::Block<'arena>> {
        self.expect(Token::LeftBrace)?;

        let mut statements: Vec<&'arena Spanned<node::Stmt>> = Vec::new_in(self.arena);

        loop {
            if matches!(*self.cursor.peek(), Token::RightBrace | Token::Eof) {
                break;
            }

            match self.parse_stmt() {
                Ok(statement) => statements.push(statement),
                Err(diagnostic) if diagnostic.severity() == Severity::Fatal => {
                    return Err(diagnostic);
                }
                Err(diagnostic) => {
                    if matches!(self.diags.emit(diagnostic), Ok(())) {
                        continue;
                    }

                    self.cursor.skip_to(Token::RightBrace);

                    break;
                }
            }
        }

        self.expect(Token::RightBrace)?;

        Ok(node::Block(statements.into_bump_slice()))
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

        let body = self.parse_block()?;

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

                Some(self.parse_expr()?)
            }
            _ => None,
        };

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::VarDecl {
            ident,
            ty,
            definition,
        })
    }

    fn parse_return(&mut self) -> Result<'diag, node::Stmt<'arena>> {
        self.expect(Token::Return)?;

        let definition = match *self.cursor.peek() {
            Token::Semicolon => None,
            _ => Some(self.parse_expr()?.into_inner()),
        };

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::Return(definition))
    }

    fn parse_assignment(
        &mut self,
        target: &'arena Spanned<node::Expr<'arena>>,
    ) -> Result<'diag, node::Stmt<'arena>> {
        self.expect(Token::Equals)?;

        let value = self.parse_expr()?;

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::Assignment {
            target,
            value: self.arena.alloc(value),
        })
    }

    fn parse_expr(&mut self) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        self.parse_binary_expr(0)
    }

    fn parse_binary_expr(&mut self, min_power: u8) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        check_depth!(self);

        let start = self.cursor.peek().span();

        let mut lhs = self.parse_factor()?;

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
            .spanned(source::Span::between(start, self.cursor.peek().span()));
        }

        Ok(lhs)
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
            .spanned(source::Span::between(start, self.cursor.peek().span()));
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<'diag, Spanned<node::Expr<'arena>>> {
        let Spanned(token, span) = self.cursor.next();

        let primary = match token {
            Token::Identifier(index) => node::Ident::new(index).into(),
            Token::String(index) => node::Expr::String(index),
            Token::Integer(value) => node::Expr::Integer(value),
            Token::LeftParen => {
                let expr = self.parse_expr()?;

                self.expect(Token::RightParen)?;

                node::Expr::Group(self.arena.alloc(expr))
            }
            token => {
                return Err(self.diags.create(UnexpectedToken::new_spanned(
                    "expression",
                    token,
                    span,
                )));
            }
        }
        .spanned(source::Span::between(span, self.cursor.peek().span()));

        Ok(primary)
    }
}
