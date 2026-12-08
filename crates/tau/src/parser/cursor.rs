use crate::{
    lexer::token::{Token, TokenStream},
    source::{self, Spanned},
};

pub struct Cursor {
    tokens: TokenStream,

    pos: u32,
    prev_end: source::Pos,
}

impl Cursor {
    pub fn new(tokens: TokenStream) -> Self {
        debug_assert!(tokens.last().is_some_and(|token| **token == Token::Eof));

        Self {
            tokens,

            pos: 0,
            prev_end: source::Pos::default(),
        }
    }

    fn nth(&self, n: u32) -> Spanned<Token> {
        self.tokens[(self.pos + n).min(self.tokens.len() as u32 - 1) as usize]
    }

    pub fn peek(&self) -> Spanned<Token> {
        self.nth(0)
    }

    pub fn next(&mut self) -> Spanned<Token> {
        let token = self.peek();

        self.prev_end = token.span().end;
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

    pub fn synchronize(&mut self) {
        let mut depth: u16 = 0;

        loop {
            match self.peek().into_inner() {
                Token::Eof => return,
                Token::Var | Token::Func | Token::If | Token::Return if depth == 0 => return,
                Token::Semicolon if depth == 0 => {
                    self.next();

                    return;
                }
                Token::RightBrace if depth == 0 => return,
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
}

#[cfg(test)]
mod tests {
    use crate::source;

    use super::*;
    use alloc::boxed::Box;
    use assert2::check;

    #[test]
    fn test_peek() {
        let tokens: TokenStream = Box::new([
            Token::Eof.spanned(source::Span::new(source::Pos::new(0), source::Pos::new(0)))
        ]);
        let cursor = Cursor::new(tokens.clone());

        check!(cursor.peek() == tokens[0]);
    }

    #[test]
    fn test_next() {
        let tokens: TokenStream = Box::new([
            Token::Invalid.spanned(source::Span::new(source::Pos::new(0), source::Pos::new(1))),
            Token::Eof.spanned(source::Span::new(source::Pos::new(1), source::Pos::new(1))),
        ]);
        let mut cursor = Cursor::new(tokens.clone());

        check!(cursor.next() == tokens[0]);
        check!(cursor.next() == tokens[1]);
    }

    #[test]
    fn test_skip_if() {
        let tokens: TokenStream = Box::new([
            Token::Invalid.spanned(source::Span::new(source::Pos::new(0), source::Pos::new(1))),
            Token::Eof.spanned(source::Span::new(source::Pos::new(1), source::Pos::new(1))),
        ]);
        let mut cursor = Cursor::new(tokens.clone());

        check!(cursor.skip_if(|token| token == Token::Invalid));
        check!(!cursor.skip_if(|token| token == Token::Eof));
    }
}
