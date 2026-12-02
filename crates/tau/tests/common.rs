use bumpalo::Bump;
use tau::{
    ast::Ast,
    diagnostics::DiagnosticEngine,
    lexer::{
        Lexer,
        pool::{self, Pool},
        token::TokenStream,
    },
    parser::Parser,
    source,
};

pub fn lex<'src>(
    text: impl Into<&'src str>,
) -> (
    Pool<pool::Resolved>,
    &'static mut DiagnosticEngine<'static>,
    TokenStream,
) {
    let mut map = source::Map::new();
    let id = map.add(source::Entry::new("", text));

    let entry = map.get(id);
    let diagnostics = Box::leak(Box::new(DiagnosticEngine::new(Box::leak(Box::new(
        Bump::new(),
    )))));

    let lexer = Lexer::new(entry, diagnostics);
    let (tokens, pool) = lexer.lex();

    (pool, diagnostics, tokens)
}

pub fn parse<'src>(
    text: impl Into<&'src str>,
) -> (
    &'static Bump,
    Ast<'static>,
    Pool<pool::Resolved>,
    &'static mut DiagnosticEngine<'static>,
) {
    let (pool, diagnostics, tokens) = lex(text);

    let arena = Box::leak(Box::new(Bump::new()));

    let parser = Parser::new(tokens, arena, diagnostics);
    let ast = parser.parse();

    (arena, ast, pool, diagnostics)
}
