use tau::{
    diagnostics::Diagnostics,
    lexer::{
        Lexer,
        pool::Pool,
        token::{Dump, TokenStream},
    },
    source,
};

pub fn lex(text: impl Into<Box<str>>) -> (Pool, &'static mut Diagnostics, TokenStream) {
    let mut map = source::Map::new();
    let id = map.add(source::Entry::new("", text));

    let entry = map.get(id);
    let diagnostics = Box::leak(Box::new(Diagnostics::new()));

    let mut lexer = Lexer::new(entry, diagnostics);
    let tokens = lexer.lex();

    (lexer.pool(), diagnostics, tokens)
}

pub fn dump(text: impl Into<Box<str>>) -> String {
    let (pool, diagnostics, tokens) = lex(text);

    format!("{}---\n{}", Dump::new(&tokens, &pool), diagnostics)
}
