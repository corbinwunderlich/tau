use alloc::vec::Vec;
use bumpalo::{Bump, boxed::Box};

use crate::{
    ast::{
        Ast,
        node::{self, BinOp},
    },
    diagnostics::{Diagnostic, Diagnostics},
    lexer::token::{Token, TokenStream},
    parser::{
        cursor::Cursor,
        diagnostics::{OneOf, UnexpectedToken},
    },
    source,
};

mod cursor;
mod diagnostics;

pub struct Parser<'arena, 'diag> {
    cursor: Cursor,

    arena: &'arena Bump,
    diagnostics: &'diag mut Diagnostics,
}

type Result<T> = core::result::Result<T, Option<(alloc::boxed::Box<dyn Diagnostic>, source::Span)>>;

impl<'arena, 'diag> Parser<'arena, 'diag> {
    pub fn new(
        tokens: TokenStream,
        arena: &'arena Bump,
        diagnostics: &'diag mut Diagnostics,
    ) -> Self {
        Self {
            cursor: Cursor::new(tokens),

            arena,
            diagnostics,
        }
    }

    fn add_diagnostic(
        &mut self,
        diagnostic: Option<(alloc::boxed::Box<dyn Diagnostic>, source::Span)>,
    ) {
        let Some((diagnostic, span)) = diagnostic else {
            return;
        };

        self.diagnostics.add(diagnostic, span);
    }

    pub fn parse(&mut self) -> Ast<'arena> {
        let mut nodes: Vec<node::Stmt> = Vec::new();

        loop {
            if self.cursor.peek().0 == Token::Eof {
                break;
            }

            match self.parse_stmt() {
                Ok(stmt) => {
                    nodes.push(stmt);
                }
                Err(diagnostic) => {
                    self.add_diagnostic(diagnostic);
                }
            }
        }

        Ast {
            nodes: Box::from_iter_in(nodes, self.arena),
        }
    }

    fn expect(&mut self, expected: Token) -> Result<()> {
        match self.cursor.next() {
            (token, _) if token == expected => Ok(()),
            (token, span) => Err(Some((UnexpectedToken::new(expected, token).into(), span))),
        }
    }

    fn expect_ident(&mut self) -> Result<node::Ident> {
        match self.cursor.next() {
            (Token::Identifier(index), _) => Ok(node::Ident::new(index)),
            (token, span) => Err(Some((
                UnexpectedToken::new("identifier", token).into(),
                span,
            ))),
        }
    }

    fn expect_type(&mut self) -> Result<node::Type> {
        match self.cursor.next() {
            (Token::Type(index), _) => Ok(node::Type::new(index)),
            (token, span) => Err(Some((UnexpectedToken::new("type", token).into(), span))),
        }
    }

    fn parse_stmt(&mut self) -> Result<node::Stmt<'arena>> {
        let (token, _) = self.cursor.peek();

        let stmt: node::Stmt = match token {
            Token::LeftBrace => self.parse_block()?.into(),
            Token::Func => self.parse_function_decl()?,
            Token::Var => self.parse_var_decl()?,
            Token::Return => self.parse_return()?,
            _ => {
                let expr = self.parse_factor()?;

                match self.cursor.peek() {
                    (Token::Equals, _) => self.parse_assignment(expr)?,
                    (Token::Semicolon, _) => {
                        self.cursor.next();

                        expr.into()
                    }
                    (token, span) => {
                        return Err(Some((
                            UnexpectedToken::new(
                                OneOf::new([Token::Equals, Token::Semicolon]),
                                token,
                            )
                            .into(),
                            span,
                        )));
                    }
                }
            }
        };

        Ok(stmt)
    }

    fn parse_block(&mut self) -> Result<node::Block<'arena>> {
        self.expect(Token::LeftBrace)?;

        let mut statements: Vec<node::Stmt> = Vec::new();

        loop {
            if matches!(self.cursor.peek().0, Token::RightBrace | Token::Eof) {
                break;
            }

            match self.parse_stmt() {
                Ok(statement) => statements.push(statement),
                Err(diagnostic) => self.add_diagnostic(diagnostic),
            }
        }

        self.expect(Token::RightBrace)?;

        Ok(node::Block(Box::from_iter_in(statements, self.arena)))
    }

    fn parse_function_decl(&mut self) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Func)?;

        let ident = self.expect_ident()?;

        self.expect(Token::LeftParen)?;

        let mut params: Vec<(node::Ident, node::Type)> = Vec::new();

        if self.cursor.peek().0 != Token::RightParen {
            let param_ident = self.expect_ident()?;
            let param_type = self.expect_type()?;

            params.push((param_ident, param_type));

            loop {
                if self.cursor.peek().0 != Token::Comma {
                    break;
                }

                self.cursor.next();

                let param_ident = self.expect_ident()?;
                let param_type = self.expect_type()?;

                params.push((param_ident, param_type));
            }
        }

        self.expect(Token::RightParen)?;

        let params = Box::from_iter_in(params, self.arena);

        let return_type = if let (Token::Type(index), _) = self.cursor.peek() {
            self.cursor.next();

            Some(node::Type::new(index))
        } else {
            None
        };

        let body = self.parse_block()?;

        Ok(node::Stmt::FunctionDecl {
            ident,
            params,
            return_type,
            body,
        })
    }

    fn parse_var_decl(&mut self) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Var)?;

        let ident = self.expect_ident()?;
        let ty = self.expect_type()?;

        let definition = if self.cursor.peek().0 == Token::Equals {
            self.cursor.next();

            Some(self.parse_expr()?)
        } else {
            None
        };

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::VarDecl {
            ident,
            ty,
            definition,
        })
    }

    fn parse_return(&mut self) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Return)?;

        let definition = if self.cursor.peek().0 == Token::Semicolon {
            None
        } else {
            Some(self.parse_expr()?)
        };

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::Return(definition))
    }

    fn parse_assignment(&mut self, target: node::Expr<'arena>) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Equals)?;

        let value = self.parse_expr()?;

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::Assignment { target, value })
    }

    fn parse_expr(&mut self) -> Result<node::Expr<'arena>> {
        self.parse_binary_expr(0)
    }

    fn parse_binary_expr(&mut self, min_power: u8) -> Result<node::Expr<'arena>> {
        let mut lhs = self.parse_factor()?;

        loop {
            let op = match self.cursor.peek().0 {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                Token::Asterisk => BinOp::Mult,
                Token::ForwardSlash => BinOp::Div,
                _ => break,
            };

            let power = op.power();

            if power.0.get() < min_power {
                break;
            }

            self.cursor.next();

            let rhs = Box::new_in(self.parse_binary_expr(power.1.get())?, self.arena);

            lhs = node::Expr::Binary {
                lhs: Box::new_in(lhs, self.arena),
                op,
                rhs,
            }
        }

        Ok(lhs)
    }

    fn parse_factor(&mut self) -> Result<node::Expr<'arena>> {
        let mut expr = self.parse_primary()?;

        while self.cursor.peek().0 == Token::LeftParen {
            self.cursor.next();

            let mut args: Vec<node::Expr> = Vec::new();

            if self.cursor.peek().0 != Token::RightParen {
                let arg = self.parse_expr()?;
                args.push(arg);

                while self.cursor.peek().0 == Token::Comma {
                    self.cursor.next();

                    let arg = self.parse_expr()?;
                    args.push(arg);
                }
            }

            let args = Box::from_iter_in(args, self.arena);

            self.expect(Token::RightParen)?;

            expr = node::Expr::Call {
                callee: Box::new_in(expr, self.arena),
                args,
            };
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<node::Expr<'arena>> {
        let (token, span) = self.cursor.next();

        let primary: node::Expr = match token {
            Token::Identifier(index) => node::Ident::new(index).into(),
            Token::String(index) => node::Expr::String(index),
            Token::Integer(value) => node::Expr::Integer(value),
            Token::LeftParen => {
                let expr = Box::new_in(self.parse_expr()?, self.arena);

                self.expect(Token::RightParen)?;

                node::Expr::Group(expr)
            }
            token => {
                return Err(Some((
                    UnexpectedToken::new("expression", token).into(),
                    span,
                )));
            }
        };

        Ok(primary)
    }
}
