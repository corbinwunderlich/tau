use bumpalo::{Bump, collections::Vec};

use crate::{
    ast::{
        Args, Assignment, Ast, Block, Branch, Call, Chain, Expr, FunctionDecl, Ident, If, Item,
        Return, Stmt, Type, VarDecl, While, op,
    },
    diagnostics::{Diagnostic, DiagnosticEngine, Severity, TooManyErrors},
    lexer::{Lex, token::Token},
    parser::{
        cursor::Cursor,
        diagnostics::{
            CannotHaveTwoNots, CannotMixAndOr, CannotNegateInsideExponentiation, CannotNegateTwice,
            MAX_DEPTH, MaxDepthExceeded, UnexpectedToken,
        },
    },
    source::{HasSpan as _, Spanned},
};

mod cursor;
mod diagnostics;

pub struct Parser<'arena, 'd, 'diag, L: Lex<'arena>> {
    cursor: Cursor<'arena, L>,
    depth: u16,

    arena: &'arena Bump,
    diags: &'d DiagnosticEngine<'diag>,
}

type Result<'diag, T> = core::result::Result<T, Option<&'diag dyn Diagnostic>>;

impl<'arena, 'd, 'diag, L: Lex<'arena>> Parser<'arena, 'd, 'diag, L> {
    pub fn new(lexer: L, arena: &'arena Bump, diagnostics: &'d DiagnosticEngine<'diag>) -> Self {
        Self {
            cursor: Cursor::new(lexer),
            depth: 0,

            arena,
            diags: diagnostics,
        }
    }

    #[must_use]
    pub fn parse(mut self) -> Ast<'arena> {
        let mut nodes: Vec<Spanned<Item>> = Vec::new_in(self.arena);

        loop {
            if self.diags.is_fatal() || self.cursor.peek().0 == Token::Eof {
                break;
            }

            let prev_span = self.cursor.peek().span();

            match self.parse_item() {
                Ok(item) => {
                    nodes.push(item);
                }
                Err(Some(diagnostic)) if diagnostic.severity() == Severity::Fatal => {
                    let _ = self.diags.emit(diagnostic);

                    break;
                }
                Err(Some(diagnostic)) => match self.diags.emit(diagnostic) {
                    Ok(()) => {
                        if self.cursor.peek().span() == prev_span {
                            self.cursor.next();
                        }
                    }
                    Err(TooManyErrors) => break,
                },
                Err(None) => {}
            }
        }

        Ast {
            nodes: nodes.into_bump_slice(),
            pool: self.cursor.pool(),
        }
    }

    fn expect(&mut self, expected: Token) -> Result<'diag, ()> {
        match self.cursor.peek() {
            Spanned(token, _) if token == expected => {
                self.cursor.next();

                Ok(())
            }
            Spanned(token, span) => Err(Some(
                self.diags
                    .create(UnexpectedToken::new_spanned(expected, token, span)),
            )),
        }
    }

    fn expect_ident(&mut self) -> Result<'diag, Spanned<Ident>> {
        match self.cursor.peek() {
            Spanned(Token::Identifier(index), span) => {
                self.cursor.next();

                Ok(Ident::new(index).spanned(span))
            }
            Spanned(token, span) => Err(Some(self.diags.create(UnexpectedToken::new_spanned(
                "an identifier",
                token,
                span,
            )))),
        }
    }

    fn expect_type(&mut self) -> Result<'diag, Spanned<Type>> {
        match self.cursor.peek() {
            Spanned(Token::Type(index), span) => {
                self.cursor.next();

                Ok(Type::new(index).spanned(span))
            }
            Spanned(token, span) => Err(Some(
                self.diags
                    .create(UnexpectedToken::new_spanned("a type", token, span)),
            )),
        }
    }

    fn bounded<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<'diag, T>,
    ) -> Result<'diag, T> {
        if self.depth >= MAX_DEPTH {
            return Err(Some(
                self.diags
                    .create(MaxDepthExceeded::new_spanned(self.cursor.peek().span())),
            ));
        }

        self.depth += 1;

        let parsed = parse(self);

        self.depth -= 1;

        parsed
    }

    fn parse_item(&mut self) -> Result<'diag, Spanned<Item<'arena>>> {
        let Spanned(token, start) = self.cursor.peek();

        let item: Result<'diag, Spanned<Item<'arena>>> = match token {
            Token::Func => self
                .parse_function_decl()
                .map(Item::FunctionDecl)
                .inspect_err(|_| self.cursor.synchronize()),
            _ => self.parse_stmt().map(Item::Stmt),
        }
        .map(|item| item.spanned(self.cursor.span_from(start)));

        item
    }

    fn parse_function_decl(&mut self) -> Result<'diag, FunctionDecl<'arena>> {
        self.expect(Token::Func)?;

        let ident = self.expect_ident()?;

        self.expect(Token::LeftParen)?;

        let mut params: Vec<(Spanned<Ident>, Spanned<Type>)> = Vec::new_in(self.arena);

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

        let ret = match self.cursor.peek() {
            Spanned(Token::Type(index), span) => {
                self.cursor.next();

                Some(Type::new(index).spanned(span))
            }
            _ => None,
        };

        let start = self.cursor.peek().span();
        let body = self
            .arena
            .alloc(self.parse_block()?.spanned(self.cursor.span_from(start)));

        Ok(FunctionDecl {
            ident,
            params,
            ret,
            body,
        })
    }

    fn parse_stmt(&mut self) -> Result<'diag, Spanned<Stmt<'arena>>> {
        self.bounded(Self::parse_stmt_unbounded)
    }

    fn parse_stmt_unbounded(&mut self) -> Result<'diag, Spanned<Stmt<'arena>>> {
        let Spanned(token, start) = self.cursor.peek();

        let stmt: Result<'diag, Spanned<Stmt<'arena>>> = match token {
            Token::Semicolon => {
                self.cursor.next();

                Ok(Stmt::Empty)
            }
            Token::Var => self
                .parse_var_decl()
                .map(Stmt::VarDecl)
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
                        .map(Stmt::Assignment)
                        .inspect_err(|_| self.cursor.synchronize()),
                    _ => Ok(Stmt::Expr(expr)),
                }
            }
        }
        .map(|stmt| stmt.spanned(self.cursor.span_from(start)));

        stmt
    }

    fn parse_var_decl(&mut self) -> Result<'diag, VarDecl<'arena>> {
        self.expect(Token::Var)?;

        let ident = self.expect_ident()?;
        let ty = self.expect_type()?;

        let definition = match *self.cursor.peek() {
            Token::Equals => {
                self.cursor.next();

                Some(&*self.arena.alloc(self.parse_expr()?))
            }
            _ => None,
        };

        Ok(VarDecl {
            ident,
            ty,
            definition,
        })
    }

    fn parse_assignment(
        &mut self,
        target: &'arena Spanned<Expr<'arena>>,
    ) -> Result<'diag, Assignment<'arena>> {
        self.expect(Token::Equals)?;

        let value = self.parse_expr()?;

        Ok(Assignment {
            target,
            value: self.arena.alloc(value),
        })
    }

    fn parse_block(&mut self) -> Result<'diag, Block<'arena>> {
        self.expect(Token::LeftBrace)?;

        let mut stmts: Vec<Spanned<Stmt>> = Vec::new_in(self.arena);

        while !matches!(
            *self.cursor.peek(),
            Token::RightBrace | Token::Return | Token::Eof
        ) {
            let prev_span = self.cursor.peek().span();

            match self.parse_stmt() {
                Ok(stmt) => stmts.push(stmt),
                Err(Some(diagnostic)) if diagnostic.severity() == Severity::Fatal => {
                    return Err(Some(diagnostic));
                }
                Err(Some(diagnostic)) => {
                    if self.diags.emit(diagnostic).is_err() {
                        self.cursor.skip_to(Token::RightBrace);

                        break;
                    }

                    if self.cursor.peek().span() == prev_span {
                        self.cursor.next();
                    }
                }
                Err(None) => {}
            }
        }

        let stmts = stmts.into_bump_slice();

        let ret = if *self.cursor.peek() == Token::Return {
            match self.parse_return() {
                Ok(ret) => {
                    self.cursor.skip_while(|token| token == Token::Semicolon);

                    Some(ret)
                }
                Err(Some(diagnostic)) if diagnostic.severity() == Severity::Fatal => {
                    return Err(Some(diagnostic));
                }
                Err(Some(diagnostic)) => {
                    if self.diags.emit(diagnostic).is_err() {
                        return Err(Some(diagnostic));
                    }

                    self.cursor.synchronize();

                    None
                }
                Err(None) => {
                    self.cursor.synchronize();

                    None
                }
            }
        } else {
            None
        };

        self.expect(Token::RightBrace)?;

        Ok(Block { stmts, ret })
    }

    fn parse_return(&mut self) -> Result<'diag, Return<'arena>> {
        self.expect(Token::Return)?;

        Ok(Return(match *self.cursor.peek() {
            Token::Semicolon | Token::RightBrace => None,
            _ => {
                let value = self.arena.alloc(self.parse_expr()?);

                Some(value)
            }
        }))
    }

    fn parse_expr(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        self.bounded(Self::parse_expr_unbounded)
    }

    fn parse_expr_unbounded(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        let Spanned(token, start) = self.cursor.peek();

        match token {
            Token::If => self.parse_if().map(Expr::If),
            Token::While => self.parse_while().map(Expr::While),
            Token::LeftBrace => self.parse_block().map(Expr::Block),
            _ => self.parse_logical().map(Spanned::into_inner),
        }
        .map(|expr| expr.spanned(self.cursor.span_from(start)))
    }

    fn parse_if(&mut self) -> Result<'diag, If<'arena>> {
        self.expect(Token::If)?;

        let mut branches: Vec<Branch<'arena>> = Vec::new_in(self.arena);

        branches.push(self.parse_branch()?);

        let mut else_block = None;

        while *self.cursor.peek() == Token::Else {
            self.cursor.next();

            if let Spanned(Token::LeftBrace, span) = self.cursor.peek() {
                else_block = Some(
                    &*self
                        .arena
                        .alloc(self.parse_block()?.spanned(self.cursor.span_from(span))),
                );

                break;
            }

            self.expect(Token::If)?;

            branches.push(self.parse_branch()?);
        }

        let branches = branches.into_bump_slice();

        Ok(If {
            branches,
            else_block,
        })
    }

    fn parse_branch(&mut self) -> Result<'diag, Branch<'arena>> {
        let cond = self
            .parse_logical()
            .inspect_err(|_| self.cursor.skip_past(Token::RightBrace))?;

        let start = self.cursor.peek().span();
        let body = self.parse_block()?.spanned(self.cursor.span_from(start));

        Ok(Branch { cond, body })
    }

    fn parse_while(&mut self) -> Result<'diag, While<'arena>> {
        self.expect(Token::While)?;

        let (cond, body) = self.parse_branch().map(|Branch { cond, body }| {
            (self.arena.alloc(cond), self.arena.alloc(body.into_inner()))
        })?;

        Ok(While { cond, body })
    }

    fn parse_logical(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        let start = self.cursor.peek().span();

        let first = self.parse_not()?;

        let op = match self.cursor.peek() {
            Spanned(Token::And, span) => Spanned(op::Logical::And, span),
            Spanned(Token::Or, span) => Spanned(op::Logical::Or, span),
            _ => return Ok(first),
        };

        let mut operands = Vec::new_in(self.arena);

        operands.push(first);

        loop {
            match (self.cursor.peek(), op) {
                (Spanned(Token::And, _), Spanned(op::Logical::And, _))
                | (Spanned(Token::Or, _), Spanned(op::Logical::Or, _)) => {}
                (Spanned(Token::And, and_span), Spanned(_, or_span)) => {
                    return Err(Some(
                        self.diags
                            .create(CannotMixAndOr::new_spanned(and_span, or_span, and_span)),
                    ));
                }
                (Spanned(Token::Or, or_span), Spanned(_, and_span)) => {
                    return Err(Some(
                        self.diags
                            .create(CannotMixAndOr::new_spanned(and_span, or_span, or_span)),
                    ));
                }
                _ => break,
            }

            self.cursor.next();

            operands.push(self.parse_not()?);
        }

        let op = op.into_inner();

        let operands = operands.into_bump_slice();

        Ok(Expr::Logical(op, operands).spanned(self.cursor.span_from(start)))
    }

    fn parse_expr_level<Op: 'static>(
        &mut self,
        next: impl Fn(&mut Self) -> Result<'diag, Spanned<Expr<'arena>>>,
        op: impl Fn(Token) -> Option<Op>,
        build: impl Fn(Chain<'arena, Op>) -> Expr<'arena>,
    ) -> Result<'diag, Spanned<Expr<'arena>>> {
        let start = self.cursor.peek().span();

        let first = next(self)?;

        let mut rest = Vec::new_in(self.arena);

        while let Some(op) = op(self.cursor.peek().into_inner()) {
            self.cursor.next();

            rest.push((op, next(self)?));
        }

        if rest.is_empty() {
            return Ok(first);
        }

        let first = &*self.arena.alloc(first);
        let rest = rest.into_bump_slice();

        Ok(build(Chain { first, rest }).spanned(self.cursor.span_from(start)))
    }

    fn parse_not(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        if *self.cursor.peek() != Token::Not {
            return self.parse_comparison();
        }

        let not_span = self.cursor.next().span();

        if let Spanned(Token::Not, second_not_span) = self.cursor.peek() {
            self.cursor.next();

            return Err(Some(self.diags.create(CannotHaveTwoNots::new_spanned(
                not_span,
                second_not_span,
                self.cursor.span_from(not_span),
            ))));
        }

        let expr = self.parse_comparison().map(|expr| self.arena.alloc(expr))?;

        Ok(Expr::Not(expr).spanned(self.cursor.span_from(not_span)))
    }

    fn parse_comparison(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        self.parse_expr_level(
            Self::parse_sum,
            |token| match token {
                Token::DoubleEquals => Some(op::Comparison::Eq),
                Token::NotEquals => Some(op::Comparison::Ne),
                Token::LessThan => Some(op::Comparison::Lt),
                Token::GreaterThan => Some(op::Comparison::Gt),
                Token::LessThanEquals => Some(op::Comparison::Le),
                Token::GreaterThanEquals => Some(op::Comparison::Ge),
                _ => None,
            },
            Expr::Comparison,
        )
    }

    fn parse_sum(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        self.parse_expr_level(
            Self::parse_product,
            |token| match token {
                Token::Plus => Some(op::Sum::Add),
                Token::Minus => Some(op::Sum::Sub),
                _ => None,
            },
            Expr::Sum,
        )
    }

    fn parse_product(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        self.parse_expr_level(
            Self::parse_negation,
            |token| match token {
                Token::Asterisk => Some(op::Product::Mul),
                Token::ForwardSlash => Some(op::Product::Div),
                Token::Percent => Some(op::Product::Mod),
                _ => None,
            },
            Expr::Product,
        )
    }

    fn parse_negation(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        if *self.cursor.peek() != Token::Minus {
            return self.parse_power();
        }

        let neg_span = self.cursor.next().span();

        if let Spanned(Token::Minus, second_neg_span) = self.cursor.peek() {
            self.cursor.next();

            return Err(Some(self.diags.create(CannotNegateTwice::new_spanned(
                neg_span,
                second_neg_span,
                self.cursor.span_from(neg_span),
            ))));
        }

        let expr = self.parse_factor().map(|expr| self.arena.alloc(expr))?;

        if *self.cursor.peek() == Token::DoubleAsterisk {
            return Err(Some(self.diags.create(
                CannotNegateInsideExponentiation::new_spanned(
                    neg_span,
                    self.cursor.peek().span(),
                    self.cursor.span_from(neg_span),
                ),
            )));
        }

        Ok(Expr::Negation(expr).spanned(self.cursor.span_from(neg_span)))
    }

    fn parse_power(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        let start = self.cursor.peek().span();

        let first = self.parse_factor()?;

        let mut operands = Vec::new_in(self.arena);

        if self.cursor.peek().into_inner() != Token::DoubleAsterisk {
            return Ok(first);
        }

        operands.push(first);

        while self.cursor.peek().into_inner() == Token::DoubleAsterisk {
            let operator_span = self.cursor.next().span();

            if let Spanned(Token::Minus, negation_span) = self.cursor.peek() {
                return Err(Some(self.diags.create(
                    CannotNegateInsideExponentiation::new_spanned(
                        negation_span,
                        operator_span,
                        self.cursor.span_from(start),
                    ),
                )));
            }

            operands.push(self.parse_factor()?);
        }

        let operands = operands.into_bump_slice();

        Ok(Expr::Power(operands).spanned(self.cursor.span_from(start)))
    }

    fn parse_factor(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        let start = self.cursor.peek().span();

        let callee = self.parse_primary()?;

        if *self.cursor.peek() != Token::LeftParen {
            return Ok(callee);
        }

        let mut calls = Vec::new_in(self.arena);

        while self.cursor.peek().0 == Token::LeftParen {
            let args = self.parse_call_args()?;

            calls.push(args);
        }

        let callee = self.arena.alloc(callee);
        let calls = calls.into_bump_slice();

        Ok(Expr::Call(Call { callee, calls }).spanned(self.cursor.span_from(start)))
    }

    fn parse_call_args(&mut self) -> Result<'diag, Args<'arena>> {
        self.expect(Token::LeftParen)?;

        let mut args = Vec::new_in(self.arena);

        if *self.cursor.peek() != Token::RightParen {
            args.push(self.parse_expr()?);

            while *self.cursor.peek() == Token::Comma {
                self.cursor.next();

                args.push(self.parse_expr()?);
            }
        }

        self.expect(Token::RightParen)?;

        let args = args.into_bump_slice();

        Ok(Args(args))
    }

    fn parse_primary(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        let Spanned(token, start) = self.cursor.peek();

        let primary = match token {
            Token::Identifier(index) => Expr::Ident(Ident::new(index)),
            Token::String(index) => Expr::String(index),
            Token::Integer(value) => Expr::Integer(value),
            Token::True => Expr::Bool(true),
            Token::False => Expr::Bool(false),
            Token::LeftParen => return self.parse_group(),
            Token::Invalid => {
                self.cursor.next();

                return Err(None);
            }
            token => {
                return Err(Some(self.diags.create(UnexpectedToken::new_spanned(
                    "expression",
                    token,
                    start,
                ))));
            }
        }
        .spanned({
            self.cursor.next();

            self.cursor.span_from(start)
        });

        Ok(primary)
    }

    fn parse_group(&mut self) -> Result<'diag, Spanned<Expr<'arena>>> {
        self.expect(Token::LeftParen)?;

        let expr = self.parse_expr()?;

        self.expect(Token::RightParen)?;

        Ok(expr)
    }
}
