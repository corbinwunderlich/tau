use tau::{
    lexer::{Lexer, token::TokenStream},
    source,
};

pub fn lex(text: impl Into<Box<str>>) -> (Lexer<'static>, TokenStream) {
    let entry = Box::leak(Box::new(source::Entry::new("", text)));

    let mut lexer = Lexer::new(entry);
    let tokens = lexer.lex();

    (lexer, tokens)
}
