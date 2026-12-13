use core::marker::PhantomData;

use crate::{
    lexer::{
        Lex,
        pool::{self, Pool},
        token::Token,
    },
    source::{self, Spanned},
};

pub struct Cursor<'arena, L: Lex<'arena>> {
    lexer: L,

    peeked: Spanned<Token>,
    prev_end: source::Pos,

    _arena: PhantomData<&'arena ()>,
}

impl<'arena, L: Lex<'arena>> Cursor<'arena, L> {
    pub fn new(mut lexer: L) -> Self {
        let peeked = lexer.next_token();
        let prev_end = source::Pos::default();

        Self {
            lexer,

            peeked,
            prev_end,

            _arena: PhantomData,
        }
    }

    pub const fn peek(&self) -> Spanned<Token> {
        self.peeked
    }

    pub fn next(&mut self) -> Spanned<Token> {
        let token = self.peek();

        self.prev_end = token.span().end;
        self.peeked = self.lexer.next_token();

        token
    }

    pub fn skip_if(&mut self, predicate: impl Fn(Token) -> bool) -> bool {
        let token = *self.peek();

        if !predicate(token) || token == Token::Eof {
            return false;
        }

        self.next();

        true
    }

    pub fn skip_while(&mut self, predicate: impl Fn(Token) -> bool) {
        while self.skip_if(&predicate) {}
    }

    pub fn skip_to(&mut self, token: Token) {
        self.skip_while(|t| t != token);
    }

    pub fn skip_past(&mut self, token: Token) {
        self.skip_to(token);
        self.next();
    }

    pub fn synchronize(&mut self) {
        let mut depth: u16 = 0;

        loop {
            match self.peek().into_inner() {
                Token::Eof => return,
                Token::Var
                | Token::Func
                | Token::If
                | Token::While
                | Token::Return
                | Token::RightBrace
                    if depth == 0 =>
                {
                    return;
                }
                Token::Semicolon if depth == 0 => {
                    self.next();

                    return;
                }
                Token::RightBrace => depth -= 1,
                Token::LeftBrace => depth += 1,
                _ => {}
            }

            self.next();
        }
    }

    pub const fn span_from(&self, start: source::Span) -> source::Span {
        source::Span::new(start.start, self.prev_end)
    }

    pub fn pool(self) -> Pool<pool::Resolved<'arena>> {
        self.lexer.pool()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer::test_utils::FakeLexer, source};
    use assert2::check;
    use std::vec;

    #[test]
    fn test_peek() {
        let tokens =
            vec![Token::Eof.spanned(source::Span::new(source::Pos::new(0), source::Pos::new(0)))];

        let lexer = FakeLexer::new(tokens.clone().into_iter());
        let cursor = Cursor::new(lexer);

        check!(cursor.peek() == tokens[0]);
    }

    #[test]
    fn test_next() {
        let tokens = vec![
            Token::Invalid.spanned(source::Span::new(source::Pos::new(0), source::Pos::new(1))),
            Token::Eof.spanned(source::Span::new(source::Pos::new(1), source::Pos::new(1))),
        ];
        let lexer = FakeLexer::new(tokens.clone().into_iter());
        let mut cursor = Cursor::new(lexer);

        check!(cursor.next() == tokens[0]);
        check!(cursor.next() == tokens[1]);
    }

    #[test]
    fn test_skip_if() {
        let tokens = vec![
            Token::Invalid.spanned(source::Span::new(source::Pos::new(0), source::Pos::new(1))),
            Token::Eof.spanned(source::Span::new(source::Pos::new(1), source::Pos::new(1))),
        ];
        let lexer = FakeLexer::new(tokens.clone().into_iter());
        let mut cursor = Cursor::new(lexer);

        check!(cursor.skip_if(|token| token == Token::Invalid));
        check!(!cursor.skip_if(|token| token == Token::Eof));
    }
}
