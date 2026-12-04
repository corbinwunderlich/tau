use crate::{
    lexer::token::{Token, TokenStream},
    source,
};

pub struct Cursor {
    tokens: TokenStream,
    pos: u32,
}

impl Cursor {
    pub fn new(tokens: TokenStream) -> Self {
        debug_assert!(matches!(tokens.last(), Some((Token::Eof, _))));

        Self { tokens, pos: 0 }
    }

    fn nth(&self, n: u32) -> (Token, source::Span) {
        self.tokens[(self.pos + n).min(self.tokens.len() as u32 - 1) as usize]
    }

    pub fn peek(&self) -> (Token, source::Span) {
        self.nth(0)
    }

    pub fn next(&mut self) -> (Token, source::Span) {
        let token = self.peek();

        self.pos += 1;

        token
    }

    pub fn skip_if(&mut self, predicate: impl Fn(Token) -> bool) -> bool {
        let token = self.peek().0;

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
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::boxed::Box;
    use assert2::check;

    #[test]
    fn test_peek() {
        let tokens: TokenStream = Box::new([(
            Token::Eof,
            source::Span::new(source::Pos::new(0), source::Pos::new(0)),
        )]);
        let cursor = Cursor::new(tokens.clone());

        check!(cursor.peek() == tokens[0]);
    }

    #[test]
    fn test_next() {
        let tokens: TokenStream = Box::new([
            (
                Token::Invalid,
                source::Span::new(source::Pos::new(0), source::Pos::new(1)),
            ),
            (
                Token::Eof,
                source::Span::new(source::Pos::new(1), source::Pos::new(1)),
            ),
        ]);
        let mut cursor = Cursor::new(tokens.clone());

        check!(cursor.next() == tokens[0]);
        check!(cursor.next() == tokens[1]);
    }

    #[test]
    fn test_skip_if() {
        let tokens: TokenStream = Box::new([
            (
                Token::Invalid,
                source::Span::new(source::Pos::new(0), source::Pos::new(1)),
            ),
            (
                Token::Eof,
                source::Span::new(source::Pos::new(1), source::Pos::new(1)),
            ),
        ]);
        let mut cursor = Cursor::new(tokens.clone());

        check!(cursor.skip_if(|token| token == Token::Invalid));
        check!(!cursor.skip_if(|token| token == Token::Eof));
    }
}
