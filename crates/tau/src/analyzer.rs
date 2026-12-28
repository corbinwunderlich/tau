use alloc::vec::Vec;

use bumpalo::{Bump, collections::Vec as BumpVec};

use crate::{
    analyzer::{
        diagnostics::{
            CannotCompareType, CannotShadowInSameScope, CannotUseRelationalOperatorsHere,
            DuplicateFunctionName, InvalidAssignment, NonCallableType, StringsCannotBeSubtracted,
            UndeclaredVariable, UnexpectedType, UnknownType, ValueIsNotAssignable,
            WrongNumberOfArgs,
        },
        symbols::Binding,
    },
    ast::{self, Ast},
    diagnostics::DiagnosticEngine,
    hir::{self, FunctionId, LocalId, Ty as _, op},
    lexer::pool::{self, builtin},
    source::{self, HasSpan as _, Spanned},
};

mod diagnostics;
mod symbols;

pub struct Analyzer<'arena, 'ast, 'd, 'diag> {
    arena: &'arena Bump,
    diags: &'d DiagnosticEngine<'diag>,

    ast: &'ast Ast<'ast>,

    symbols: symbols::Table<'arena>,
    body: Body,
}

struct Body {
    ret: hir::Type,
}

impl<'arena, 'ast, 'd, 'diag> Analyzer<'arena, 'ast, 'd, 'diag> {
    pub fn new(
        arena: &'arena Bump,
        diags: &'d DiagnosticEngine<'diag>,
        ast: &'ast Ast<'ast>,
    ) -> Self {
        Self {
            arena,
            diags,

            ast,

            symbols: symbols::Table::new(arena, &ast.pool),
            body: Body {
                ret: hir::Type::Unit,
            },
        }
    }

    fn collect_sigs(&mut self) {
        for function in self.ast.nodes.iter().filter_map(|item| match item {
            Spanned(ast::Item::FunctionDecl(decl), _) => Some(decl),
            _ => None,
        }) {
            if self.diags.is_fatal() {
                break;
            }

            if self
                .symbols
                .declare_function(
                    function.ident.name(),
                    hir::FunctionSignature {
                        params: self.arena.alloc_slice_fill_iter(
                            function.params.iter().map(|&(_, ty)| self.resolve_ty(ty)),
                        ),
                        ret: function
                            .ret
                            .map_or(hir::Type::Unit, |ty| self.resolve_ty(ty)),
                    },
                )
                .is_ok()
            {
                continue;
            }

            let _ = self
                .diags
                .create_and_emit(DuplicateFunctionName::new_spanned(
                    function.ident.name(),
                    function.ident.span(),
                ));
        }
    }

    fn collect_globals(&mut self) {
        for var in self.ast.nodes.iter().filter_map(|item| match item {
            Spanned(ast::Item::Stmt(Spanned(ast::Stmt::VarDecl(decl), _)), _) => Some(decl),
            _ => None,
        }) {
            if self.diags.is_fatal() {
                break;
            }

            if self
                .symbols
                .declare_global(var.ident.name(), self.resolve_ty(var.ty))
                .is_err()
            {
                let _ = self
                    .diags
                    .create_and_emit(CannotShadowInSameScope::new_spanned(
                        var.ident.name(),
                        var.ident.span(),
                    ));
            }
        }
    }

    fn collect_bodies(&mut self) -> BumpVec<'arena, hir::Function<'arena>> {
        let decls: Vec<_> = self
            .ast
            .nodes
            .iter()
            .filter_map(|item| match item {
                Spanned(ast::Item::FunctionDecl(decl), _) => Some(decl),
                _ => None,
            })
            .collect();

        let mut functions =
            BumpVec::with_capacity_in(self.symbols.function_count() + 1, self.arena);

        for (id, decl) in decls
            .iter()
            .copied()
            .enumerate()
            .take(self.symbols.function_count())
            .map(|(index, decl)| (FunctionId::new(index as u32), decl))
        {
            if self.diags.is_fatal() {
                break;
            }

            let signature = self.symbols.signature(id);

            self.body = Body { ret: signature.ret };
            self.symbols.scope.enter();

            for i in 0..signature.params.len() {
                let ident = decl.params[i].0;
                let ty = signature.params[i];

                if self.symbols.declare_local(ident.name(), ty).is_err() {
                    let _ = self
                        .diags
                        .create_and_emit(CannotShadowInSameScope::new_spanned(
                            ident.name(),
                            ident.span(),
                        ));
                }
            }

            let body = self.analyze_block(decl.body);

            if !body.ty().compatible(signature.ret) {
                let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
                    signature.ret,
                    body.ty(),
                    decl.body.span(),
                ));
            }

            let locals = self.symbols.finish_body(self.arena);

            self.symbols.scope.exit();

            functions.push(hir::Function {
                name: decl.ident.name(),
                signature,
                locals,
                body,
            });
        }

        functions
    }

    fn create_entrypoint(&mut self) -> hir::Function<'arena> {
        self.body = Body {
            ret: hir::Type::Unit,
        };

        let mut stmts = BumpVec::new_in(self.arena);

        stmts.extend(self.ast.nodes.iter().filter_map(|item| match item {
            Spanned(ast::Item::Stmt(Spanned(ast::Stmt::VarDecl(decl), _)), _) => {
                if self.diags.is_fatal() {
                    return Some(
                        hir::Stmt::Assign(hir::Assign {
                            target: hir::Location::Error.spanned(source::Span::default()),
                            ty: hir::Type::Error,
                            value: self
                                .arena
                                .alloc(hir::Expr::Error.spanned(source::Span::default())),
                        })
                        .spanned(decl.span()),
                    );
                }

                let value = self.analyze_expr(decl.init);
                let id = self.symbols.initialize_next_global();

                let ty = self.symbols.global_type(id);
                self.expect_ty(ty, &value);

                Some(
                    hir::Stmt::Assign(hir::Assign {
                        target: hir::Location::Global(id).spanned(decl.ident.span()),
                        ty,
                        value: self.arena.alloc(value.into_spanned()),
                    })
                    .spanned(decl.span()),
                )
            }
            Spanned(ast::Item::Stmt(stmt), _) => self.analyze_stmt(stmt),
            _ => None,
        }));

        hir::Function {
            name: builtin::ENTRYPOINT_FUNC,
            signature: hir::FunctionSignature {
                params: &[],
                ret: hir::Type::Unit,
            },
            locals: self.symbols.finish_body(self.arena),
            body: hir::Block {
                stmts: stmts.into_bump_slice(),
                ret: None,
            },
        }
    }

    #[must_use]
    pub fn analyze(mut self) -> hir::Program<'arena> {
        self.collect_sigs();
        self.collect_globals();
        let entrypoint = self.create_entrypoint();
        let mut functions = self.collect_bodies();
        functions.push(entrypoint);

        let functions = functions.into_bump_slice();

        hir::Program {
            globals: self.symbols.into_globals(),
            functions,
            entry: FunctionId::new(functions.len() as u32 - 1),
        }
    }

    fn resolve_ty(&self, ty: Spanned<ast::Type>) -> hir::Type {
        match ty.name() {
            builtin::INT => hir::Type::Int,
            builtin::BOOL => hir::Type::Bool,
            builtin::STR => hir::Type::Str,
            _ => {
                let _ = self
                    .diags
                    .create_and_emit(UnknownType::new_spanned(ty.name(), ty.span()));

                hir::Type::Error
            }
        }
    }

    fn expect_ty<T>(&self, expected: hir::Type, node: &hir::Typed<T>) {
        if node.ty().compatible(expected) {
            return;
        }

        let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
            expected,
            node.ty(),
            node.span(),
        ));
    }

    fn analyze_stmt(
        &mut self,
        stmt: &Spanned<ast::Stmt<'ast>>,
    ) -> Option<Spanned<hir::Stmt<'arena>>> {
        let span = stmt.span();

        match stmt.as_ref() {
            ast::Stmt::Empty => None,
            ast::Stmt::VarDecl(var) => Some(hir::Stmt::Var(self.analyze_var_decl(var))),
            ast::Stmt::Assignment(assignment) => {
                Some(hir::Stmt::Assign(self.analyze_assignment(assignment)))
            }
            ast::Stmt::Expr(expr) => {
                Some(hir::Stmt::Expr(self.arena.alloc(self.analyze_expr(expr))))
            }
        }
        .map(|stmt| stmt.spanned(span))
    }

    fn analyze_var_decl(&mut self, var: &ast::VarDecl<'ast>) -> hir::VarDecl<'arena> {
        let ty = self.resolve_ty(var.ty);

        let init = {
            let expr = &*self.arena.alloc(self.analyze_expr(var.init));
            self.expect_ty(ty, expr);

            expr
        };

        let id = self
            .symbols
            .declare_local(var.ident.name(), ty)
            .unwrap_or_else(|_| {
                let _ = self
                    .diags
                    .create_and_emit(CannotShadowInSameScope::new_spanned(
                        var.ident.name(),
                        var.ident.span(),
                    ));

                LocalId::new(0)
            });

        hir::VarDecl { id, init }
    }

    fn analyze_assignment(&mut self, assignment: &ast::Assignment<'ast>) -> hir::Assign<'arena> {
        let (location, ty) = if let ast::Expr::Ident(ident) = assignment.target.as_ref() {
            match self.symbols.lookup(ident.name()) {
                Some((Binding::Local(id), ty)) => (hir::Location::Local(id), ty),
                Some((Binding::Global(id), ty)) => (hir::Location::Global(id), ty),
                Some((Binding::Function(id), _)) => {
                    let _ = self
                        .diags
                        .create_and_emit(ValueIsNotAssignable::new_spanned(
                            hir::Type::Fn(id),
                            assignment.target.span(),
                        ));

                    (hir::Location::Error, hir::Type::Error)
                }
                None => {
                    let _ = self.diags.create_and_emit(UndeclaredVariable::new_spanned(
                        ident.name(),
                        assignment.target.span(),
                    ));

                    (hir::Location::Error, hir::Type::Error)
                }
            }
        } else {
            let _ = self.diags.create_and_emit(InvalidAssignment::new_spanned(
                assignment.target.span().to(assignment.value.span()),
            ));

            (hir::Location::Error, hir::Type::Error)
        };

        let value = self.analyze_expr(assignment.value);
        self.expect_ty(ty, &value);

        hir::Assign {
            target: location.spanned(assignment.target.span()),
            ty,
            value: self.arena.alloc(value.into_spanned()),
        }
    }

    fn analyze_expr(&mut self, expr: &Spanned<ast::Expr<'ast>>) -> hir::Typed<hir::Expr<'arena>> {
        match expr {
            Spanned(ast::Expr::If(node), span) => {
                let node = self.analyze_if(node);
                let ty = node.ty();

                hir::Expr::If(node).spanned(*span).typed(ty)
            }
            Spanned(ast::Expr::While(node), span) => {
                let node = self.arena.alloc(self.analyze_while(node));

                hir::Expr::While(node).spanned(*span).typed(node.ty())
            }
            Spanned(ast::Expr::Block(block), span) => {
                let block = self.analyze_block(block);
                let ty = block.ty();

                hir::Expr::Block(block).spanned(*span).typed(ty)
            }
            &Spanned(ast::Expr::Logical(op, operands), span) => self
                .analyze_logical(op, operands)
                .spanned(span)
                .typed(hir::Type::Bool),
            &Spanned(ast::Expr::Not(expr), span) => {
                self.analyze_not(expr).spanned(span).typed(hir::Type::Bool)
            }
            Spanned(ast::Expr::Comparison(chain), span) => self
                .analyze_comparison(chain)
                .spanned(*span)
                .typed(hir::Type::Bool),
            Spanned(ast::Expr::Sum(chain), span) => {
                let (sum, ty) = self.analyze_sum(chain);

                sum.spanned(*span).typed(ty)
            }
            Spanned(ast::Expr::Product(chain), span) => {
                hir::Expr::Product(self.analyze_product(chain))
                    .spanned(*span)
                    .typed(hir::Type::Int)
            }
            &Spanned(ast::Expr::Negation(expr), span) => self
                .analyze_negation(expr)
                .spanned(span)
                .typed(hir::Type::Int),
            &Spanned(ast::Expr::Power(operands), span) => self
                .analyze_power(operands)
                .spanned(span)
                .typed(hir::Type::Int),
            Spanned(ast::Expr::Call(call), span) => {
                let call = self.arena.alloc(self.analyze_call(call));

                hir::Expr::Call(call).spanned(*span).typed(call.ty())
            }
            &Spanned(ast::Expr::Ident(ident), span) => {
                let (expr, ty) = self.analyze_ident(ident.spanned(span));

                expr.spanned(span).typed(ty)
            }
            &Spanned(ast::Expr::String(index), span) => Self::analyze_string(index)
                .spanned(span)
                .typed(hir::Type::Str),
            &Spanned(ast::Expr::Integer(value), span) => Self::analyze_integer(value)
                .spanned(span)
                .typed(hir::Type::Int),
            &Spanned(ast::Expr::Bool(value), span) => Self::analyze_bool(value)
                .spanned(span)
                .typed(hir::Type::Bool),
        }
    }

    fn analyze_if(&mut self, node: &ast::If<'ast>) -> hir::If<'arena> {
        let mut ty = hir::Type::Error;

        let branches = self
            .arena
            .alloc_slice_fill_iter(node.branches.iter().enumerate().map(|(i, branch)| {
                let cond = self.analyze_expr(&branch.cond);
                self.expect_ty(hir::Type::Bool, &cond);

                let body = self.analyze_block(&branch.body);

                if i == 0 {
                    ty = body.ty();
                }

                if !body.ty().compatible(ty) {
                    let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
                        ty,
                        body.ty(),
                        branch.body.span(),
                    ));
                }

                hir::Branch {
                    cond: cond.into_spanned(),
                    body,
                }
            }));

        let else_block = node.else_block.map(|block| {
            let typed = &*self.arena.alloc(self.analyze_block(block));

            if !typed.ty().compatible(ty) {
                let _ = self.diags.create_and_emit(UnexpectedType::new_spanned(
                    ty,
                    typed.ty(),
                    block.span(),
                ));
            }

            typed
        });

        hir::If {
            branches,
            else_block,
        }
    }

    fn analyze_while(&mut self, node: &ast::While<'ast>) -> hir::While<'arena> {
        let cond = self.analyze_expr(node.cond);
        self.expect_ty(hir::Type::Bool, &cond);

        let body = self.analyze_block(node.body);

        hir::While {
            cond: cond.into_spanned(),
            body,
        }
    }

    fn analyze_block(&mut self, block: &ast::Block<'ast>) -> hir::Block<'arena> {
        self.symbols.scope.enter();

        let mut stmts = BumpVec::new_in(self.arena);
        stmts.extend(
            block
                .stmts
                .iter()
                .filter_map(|stmt| self.analyze_stmt(stmt)),
        );
        let stmts = stmts.into_bump_slice();

        let ret = block
            .ret
            .as_ref()
            .map(|Spanned(ast::Return(expr), span)| {
                let ret = hir::Return {
                    value: expr
                        .as_ref()
                        .map(|expr| &*self.arena.alloc(self.analyze_expr(expr))),
                };
                let ty = ret.ty();

                ret.spanned(*span).typed(ty)
            })
            .map(|ret| {
                self.expect_ty(self.body.ret, &ret);

                ret.into_inner()
            });

        self.symbols.scope.exit();

        hir::Block { stmts, ret }
    }

    fn analyze_logical(
        &mut self,
        op: ast::op::Logical,
        operands: &[Spanned<ast::Expr<'ast>>],
    ) -> hir::Expr<'arena> {
        let operands = self
            .arena
            .alloc_slice_fill_iter(operands.iter().map(|expr| {
                let operand = self.analyze_expr(expr);
                self.expect_ty(hir::Type::Bool, &operand);

                operand.into_spanned()
            }));

        hir::Expr::Logical(op, operands)
    }

    fn analyze_not(&mut self, expr: &Spanned<ast::Expr<'ast>>) -> hir::Expr<'arena> {
        let expr = self.arena.alloc(self.analyze_expr(expr));
        self.expect_ty(hir::Type::Bool, expr);

        hir::Expr::Unary(op::Unary::Not, expr)
    }

    fn analyze_comparison(
        &mut self,
        comparison: &ast::Chain<'ast, ast::op::Comparison>,
    ) -> hir::Expr<'arena> {
        let first = self.analyze_expr(comparison.first);

        match first.ty() {
            hir::Type::Int => {
                let rest =
                    self.arena
                        .alloc_slice_fill_iter(comparison.rest.iter().map(|(op, expr)| {
                            let expr = self.analyze_expr(expr);
                            self.expect_ty(hir::Type::Int, &expr);

                            (*op, expr.into_spanned())
                        }));

                hir::Expr::IntComparison(hir::Chain {
                    first: self.arena.alloc(first.into_spanned()),
                    rest,
                })
            }
            hir::Type::Bool => {
                let rest =
                    self.arena
                        .alloc_slice_fill_iter(comparison.rest.iter().map(|(op, expr)| {
                            let expr = self.analyze_expr(expr);
                            self.expect_ty(hir::Type::Bool, &expr);

                            let op = {
                                use ast::op::Comparison as Cmp;
                                use hir::op::BoolComparison as BoolCmp;

                                match op {
                                    Cmp::Eq => BoolCmp::Eq,
                                    Cmp::Ne => BoolCmp::Ne,
                                    _ => {
                                        let _ = self.diags.create_and_emit(
                                            CannotUseRelationalOperatorsHere::new_spanned(
                                                expr.span(),
                                            ),
                                        );

                                        BoolCmp::Eq
                                    }
                                }
                            };

                            (op, expr.into_spanned())
                        }));

                hir::Expr::BoolComparison(hir::Chain {
                    first: self.arena.alloc(first.into_spanned()),
                    rest,
                })
            }
            hir::Type::Str => {
                let rest =
                    self.arena
                        .alloc_slice_fill_iter(comparison.rest.iter().map(|(op, expr)| {
                            let expr = self.analyze_expr(expr);
                            self.expect_ty(hir::Type::Str, &expr);

                            let op = {
                                use ast::op::Comparison as Cmp;
                                use hir::op::StrComparison as StrCmp;

                                match op {
                                    Cmp::Eq => StrCmp::Eq,
                                    Cmp::Ne => StrCmp::Ne,
                                    _ => {
                                        let _ = self.diags.create_and_emit(
                                            CannotUseRelationalOperatorsHere::new_spanned(
                                                expr.span(),
                                            ),
                                        );

                                        StrCmp::Eq
                                    }
                                }
                            };

                            (op, expr.into_spanned())
                        }));

                hir::Expr::StrComparison(hir::Chain {
                    first: self.arena.alloc(first.into_spanned()),
                    rest,
                })
            }
            ty @ (hir::Type::Unit | hir::Type::Never | hir::Type::Fn(_)) => {
                let _ = self
                    .diags
                    .create_and_emit(CannotCompareType::new_spanned(ty, first.span()));

                hir::Expr::Error
            }
            hir::Type::Error => hir::Expr::Error,
        }
    }

    fn analyze_sum(
        &mut self,
        sum: &ast::Chain<'ast, ast::op::Sum>,
    ) -> (hir::Expr<'arena>, hir::Type) {
        let first = self.analyze_expr(sum.first);

        match first.ty() {
            hir::Type::Int => {
                let rest = self
                    .arena
                    .alloc_slice_fill_iter(sum.rest.iter().map(|(op, expr)| {
                        let expr = self.analyze_expr(expr);
                        self.expect_ty(hir::Type::Int, &expr);

                        (*op, expr.into_spanned())
                    }));

                (
                    hir::Expr::Sum(hir::Chain {
                        first: self.arena.alloc(first.into_spanned()),
                        rest,
                    }),
                    hir::Type::Int,
                )
            }
            hir::Type::Str => {
                let mut strings = BumpVec::with_capacity_in(sum.rest.len() + 1, self.arena);
                strings.push(first.into_inner());
                strings.extend(sum.rest.iter().map(|(op, expr)| {
                    if *op == ast::op::Sum::Sub {
                        let _ = self
                            .diags
                            .create_and_emit(StringsCannotBeSubtracted::new_spanned(expr.span()));
                    }

                    let expr = self.analyze_expr(expr);
                    self.expect_ty(hir::Type::Str, &expr);

                    expr.into_inner()
                }));

                let strings = strings.into_bump_slice();

                (hir::Expr::Concat(strings), hir::Type::Str)
            }
            _ => {
                self.expect_ty(hir::Type::Int, &first);

                (hir::Expr::Error, hir::Type::Error)
            }
        }
    }

    fn analyze_product(
        &mut self,
        product: &ast::Chain<'ast, ast::op::Product>,
    ) -> hir::Chain<'arena, hir::op::Product> {
        let first = self.analyze_expr(product.first);
        self.expect_ty(hir::Type::Int, &first);

        let rest = self
            .arena
            .alloc_slice_fill_iter(product.rest.iter().map(|(op, expr)| {
                let expr = self.analyze_expr(expr);
                self.expect_ty(hir::Type::Int, &expr);

                (*op, expr.into_spanned())
            }));

        hir::Chain {
            first: self.arena.alloc(first.into_spanned()),
            rest,
        }
    }

    fn analyze_negation(&mut self, expr: &Spanned<ast::Expr<'ast>>) -> hir::Expr<'arena> {
        let expr = self.analyze_expr(expr);
        self.expect_ty(hir::Type::Int, &expr);

        hir::Expr::Unary(op::Unary::Neg, self.arena.alloc(expr.into_inner()))
    }

    fn analyze_power(&mut self, operands: &[Spanned<ast::Expr<'ast>>]) -> hir::Expr<'arena> {
        let operands = self
            .arena
            .alloc_slice_fill_iter(operands.iter().map(|expr| {
                let expr = self.analyze_expr(expr);
                self.expect_ty(hir::Type::Int, &expr);

                expr.into_spanned()
            }));

        hir::Expr::Power(operands)
    }

    fn analyze_call(&mut self, call: &ast::Call<'ast>) -> hir::Call<'arena> {
        let callee = self.analyze_expr(call.callee);

        let mut ty = callee.ty();

        let calls = self
            .arena
            .alloc_slice_try_fill_iter(call.calls.iter().map(|ast::Args(args)| {
                let id = match ty {
                    hir::Type::Fn(id) => id,
                    hir::Type::Error => return Err(()),
                    _ => {
                        let _ = self
                            .diags
                            .create_and_emit(NonCallableType::new_spanned(ty, callee.span()));

                        ty = hir::Type::Error;

                        return Err(());
                    }
                };

                let signature = self.symbols.signature(id);
                ty = signature.ret;

                if args.len() != signature.params.len() {
                    let _ = self.diags.create_and_emit(WrongNumberOfArgs::new_spanned(
                        signature.params.len(),
                        args.len(),
                        callee.span(),
                    ));
                }

                Ok((
                    ty,
                    hir::Args(self.arena.alloc_slice_fill_iter(
                        args.iter().zip(signature.params).map(|(expr, &ty)| {
                            let mut expr = self.analyze_expr(expr);
                            self.expect_ty(ty, &expr);

                            expr.1 = ty;

                            expr
                        }),
                    )),
                ))
            }))
            .unwrap_or_default();

        hir::Call {
            callee: self.arena.alloc(callee.into_inner()),
            calls,
        }
    }

    fn analyze_ident(&self, ident: Spanned<ast::Ident>) -> (hir::Expr<'arena>, hir::Type) {
        self.symbols.lookup(ident.name()).map_or_else(
            || {
                let _ = self
                    .diags
                    .create_and_emit(UndeclaredVariable::new_spanned(ident.name(), ident.span()));

                (hir::Expr::Error, hir::Type::Error)
            },
            |(binding, ty)| {
                (
                    match binding {
                        Binding::Local(id) => hir::Expr::Local(id),
                        Binding::Global(id) => hir::Expr::Global(id),
                        Binding::Function(id) => hir::Expr::Function(id),
                    },
                    ty,
                )
            },
        )
    }

    const fn analyze_string(index: pool::Index) -> hir::Expr<'arena> {
        hir::Expr::String(index)
    }

    const fn analyze_integer(integer: i64) -> hir::Expr<'arena> {
        hir::Expr::Integer(integer)
    }

    const fn analyze_bool(boolean: bool) -> hir::Expr<'arena> {
        hir::Expr::Bool(boolean)
    }
}
