use bumpalo::{Bump, collections::Vec};

use crate::{
    ast::{
        Ast,
        node::{self, BinOp},
    },
    diagnostics::DiagnosticEngine,
    lexer::token::{Token, TokenStream},
    parser::{
        cursor::Cursor,
        diagnostics::{OneOf, UnexpectedToken},
    },
};

mod cursor;
mod diagnostics;

pub struct Parser<'arena, 'd, 'diag> {
    cursor: Cursor,

    arena: &'arena Bump,
    diags: &'d mut DiagnosticEngine<'diag>,
}

enum Error {
    Recoverable,
    Fatal,
}

impl From<core::result::Result<(), ()>> for Error {
    fn from(result: core::result::Result<(), ()>) -> Self {
        result.map_or_else(|()| Error::Fatal, |()| Error::Recoverable)
    }
}

type Result<T> = core::result::Result<T, Error>;

impl<'arena, 'd, 'diag> Parser<'arena, 'd, 'diag> {
    pub fn new(
        tokens: TokenStream,
        arena: &'arena Bump,
        diagnostics: &'d mut DiagnosticEngine<'diag>,
    ) -> Self {
        Self {
            cursor: Cursor::new(tokens),

            arena,
            diags: diagnostics,
        }
    }

    #[must_use]
    pub fn parse(mut self) -> Ast<'arena> {
        let mut nodes: Vec<&'arena node::Stmt> = Vec::new_in(self.arena);

        loop {
            if self.cursor.peek().0 == Token::Eof {
                break;
            }

            match self.parse_stmt() {
                Ok(stmt) => {
                    nodes.push(stmt);
                }
                Err(Error::Recoverable) => {
                    continue;
                }
                Err(Error::Fatal) => {
                    break;
                }
            }
        }

        Ast {
            nodes: nodes.into_bump_slice(),
        }
    }

    fn expect(&mut self, expected: Token) -> Result<()> {
        match self.cursor.next() {
            (token, _) if token == expected => Ok(()),
            (token, span) => Err(self
                .diags
                .add_spanned(UnexpectedToken::new(expected, token), span)
                .into()),
        }
    }

    fn expect_ident(&mut self) -> Result<node::Ident> {
        match self.cursor.next() {
            (Token::Identifier(index), _) => Ok(node::Ident::new(index)),
            (token, span) => Err(self
                .diags
                .add_spanned(UnexpectedToken::new("identifier", token), span)
                .into()),
        }
    }

    fn expect_type(&mut self) -> Result<node::Type> {
        match self.cursor.next() {
            (Token::Type(index), _) => Ok(node::Type::new(index)),
            (token, span) => Err(self
                .diags
                .add_spanned(UnexpectedToken::new("type", token), span)
                .into()),
        }
    }

    fn parse_stmt(&mut self) -> Result<&'arena node::Stmt<'arena>> {
        let (token, _) = self.cursor.peek();

        let stmt = self.arena.alloc(match token {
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
                        return Err(self
                            .diags
                            .add_spanned(
                                UnexpectedToken::new(
                                    OneOf::new([Token::Equals, Token::Semicolon]),
                                    token,
                                ),
                                span,
                            )
                            .into());
                    }
                }
            }
        });

        Ok(stmt)
    }

    fn parse_block(&mut self) -> Result<node::Block<'arena>> {
        self.expect(Token::LeftBrace)?;

        let mut statements: Vec<&'arena node::Stmt> = Vec::new_in(self.arena);

        loop {
            if matches!(self.cursor.peek().0, Token::RightBrace | Token::Eof) {
                break;
            }

            match self.parse_stmt() {
                Ok(statement) => statements.push(statement),
                Err(Error::Recoverable) => continue,
                Err(Error::Fatal) => break,
            }
        }

        self.expect(Token::RightBrace)?;

        Ok(node::Block(statements.into_bump_slice()))
    }

    fn parse_function_decl(&mut self) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Func)?;

        let ident = self.expect_ident()?;

        self.expect(Token::LeftParen)?;

        let mut params: Vec<(node::Ident, node::Type)> = Vec::new_in(self.arena);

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

        let params = params.into_bump_slice();

        let return_type = match self.cursor.peek().0 {
            Token::Type(index) => {
                self.cursor.next();

                Some(node::Type::new(index))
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

    fn parse_var_decl(&mut self) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Var)?;

        let ident = self.expect_ident()?;
        let ty = self.expect_type()?;

        let definition = match self.cursor.peek().0 {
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

    fn parse_return(&mut self) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Return)?;

        let definition = match self.cursor.peek().0 {
            Token::Semicolon => None,
            _ => Some(self.parse_expr()?),
        };

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::Return(definition))
    }

    fn parse_assignment(
        &mut self,
        target: &'arena node::Expr<'arena>,
    ) -> Result<node::Stmt<'arena>> {
        self.expect(Token::Equals)?;

        let value = self.parse_expr()?;

        self.expect(Token::Semicolon)?;

        Ok(node::Stmt::Assignment { target, value })
    }

    fn parse_expr(&mut self) -> Result<&'arena node::Expr<'arena>> {
        self.parse_binary_expr(0)
    }

    fn parse_binary_expr(&mut self, min_power: u8) -> Result<&'arena node::Expr<'arena>> {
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

            let rhs = self.parse_binary_expr(power.1.get())?;

            lhs = self.arena.alloc(node::Expr::Binary { lhs, op, rhs });
        }

        Ok(lhs)
    }

    fn parse_factor(&mut self) -> Result<&'arena node::Expr<'arena>> {
        let mut expr = self.parse_primary()?;

        while self.cursor.peek().0 == Token::LeftParen {
            self.cursor.next();

            let mut args: Vec<&'arena node::Expr> = Vec::new_in(self.arena);

            if self.cursor.peek().0 != Token::RightParen {
                let arg = self.parse_expr()?;
                args.push(arg);

                while self.cursor.peek().0 == Token::Comma {
                    self.cursor.next();

                    let arg = self.parse_expr()?;
                    args.push(arg);
                }
            }

            let args = args.into_bump_slice();

            self.expect(Token::RightParen)?;

            expr = self.arena.alloc(node::Expr::Call { callee: expr, args });
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<&'arena node::Expr<'arena>> {
        let (token, span) = self.cursor.next();

        let primary = self.arena.alloc(match token {
            Token::Identifier(index) => node::Ident::new(index).into(),
            Token::String(index) => node::Expr::String(index),
            Token::Integer(value) => node::Expr::Integer(value),
            Token::LeftParen => {
                let expr = self.parse_expr()?;

                self.expect(Token::RightParen)?;

                node::Expr::Group(expr)
            }
            token => {
                return Err(self
                    .diags
                    .add_spanned(UnexpectedToken::new("expression", token), span)
                    .into());
            }
        });

        Ok(primary)
    }
}
