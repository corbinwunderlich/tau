use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use crate::{
    diagnostics::Diagnostics,
    lexer::{
        cursor::Cursor,
        diagnostics::*,
        pool::Pool,
        token::{Keyword, Literal, Symbol, Token, TokenStream},
    },
    source,
};

mod cursor;
mod diagnostics;
pub mod pool;
pub mod token;

#[derive(Debug, Clone, Copy)]
pub enum Base {
    Binary = 2,
    Octal = 8,
    Decimal = 10,
    Hex = 16,
}

impl fmt::Display for Base {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Binary => "binary",
            Self::Octal => "octal",
            Self::Decimal => "decimal",
            Self::Hex => "hex",
        })
    }
}

pub struct Lexer<'src, 'diag> {
    cursor: Cursor<'src>,
    pool: Pool,

    diagnostics: &'diag mut Diagnostics,
}

impl<'src, 'diag> Lexer<'src, 'diag> {
    pub fn new(source_entry: &'src source::Entry, diagnostics: &'diag mut Diagnostics) -> Self {
        Self {
            cursor: Cursor::new(source_entry),
            pool: Pool::new(),

            diagnostics,
        }
    }

    pub fn lex(&mut self) -> TokenStream {
        let mut tokens: Vec<Token> = Vec::new();

        loop {
            self.skip_whitespace_and_tokens();

            let token = self.next_token();

            tokens.push(token);

            if matches!(token, Token::Eof) {
                break;
            }
        }

        tokens.into_boxed_slice()
    }

    pub fn pool(self) -> Pool {
        self.pool
    }

    fn span_from(&self, start: source::Pos) -> source::Span {
        source::Span::new(start, self.cursor.pos())
    }

    fn skip_whitespace_and_tokens(&mut self) {
        while let Some(character) = self.cursor.current() {
            if character.is_whitespace() {
                self.cursor.advance();

                continue;
            }

            if character != '#' {
                return;
            }

            self.cursor.take_while(|c| c != '\n');
        }
    }

    fn read_escape_sequence(&mut self) -> Option<char> {
        let start = self.cursor.pos();

        let character = self.cursor.bump();

        match character {
            None => {
                self.diagnostics
                    .add(UnterminatedEscapeSequence::new(self.span_from(start)));

                None
            }
            Some('0') => Some('\0'),
            Some('n') => Some('\n'),
            Some('t') => Some('\t'),
            Some('r') => Some('\r'),
            Some('\\') => Some('\\'),
            Some('\'') => Some('\''),
            Some('"') => Some('"'),
            Some('x') => {
                let digits = self.cursor.take(2);

                let Ok(value) = u8::from_str_radix(digits, 16) else {
                    self.diagnostics
                        .add(InvalidHexEscapeSequence::new(self.span_from(start)));

                    return None;
                };

                Some(char::from(value))
            }
            _ => {
                self.diagnostics
                    .add(BadEscapeSequence::new(self.span_from(start)));

                None
            }
        }
    }

    fn read_word(&mut self) -> Token {
        let start = self.cursor.pos();
        let word = self.cursor.take_while(|c| c.is_alphanumeric());

        if word.chars().next().is_some_and(|c| c.is_uppercase()) {
            let index = self.pool.insert_identifier(word);

            return Token::Type(self.span_from(start), index);
        }

        if let Some(keyword) = Keyword::lookup(word) {
            return Token::Keyword(self.span_from(start), keyword);
        }

        let index = self.pool.insert_identifier(word);

        Token::Identifier(self.span_from(start), index)
    }

    fn read_symbol(&mut self) -> Option<Token> {
        let start = self.cursor.pos();

        let Some(symbol) = Symbol::lookup(&mut self.cursor) else {
            self.diagnostics
                .add(InvalidToken::new(self.span_from(start)));

            return None;
        };

        Some(Token::Symbol(self.span_from(start), symbol))
    }

    fn read_number(&mut self) -> Option<Token> {
        let start = self.cursor.pos();

        let base = if self.cursor.current().is_some_and(|c| c == '0') {
            match self.cursor.peek().unwrap_or('\0') {
                'x' | 'X' => {
                    self.cursor.advance_by(2);

                    Base::Hex
                }
                'o' | 'O' => {
                    self.cursor.advance_by(2);

                    Base::Octal
                }
                'b' | 'B' => {
                    self.cursor.advance_by(2);

                    Base::Binary
                }
                _ => Base::Decimal,
            }
        } else {
            Base::Decimal
        };

        let digits = self.cursor.take_while(|c| c.is_digit(base as u32));

        if digits.is_empty() {
            self.diagnostics
                .add(BadIntegerLiteral::new(self.span_from(start), base));

            return None;
        }

        if self.cursor.current().is_some_and(|c| c.is_alphanumeric()) {
            self.cursor.take_while(|c| c.is_alphanumeric());

            self.diagnostics
                .add(BadIntegerLiteral::new(self.span_from(start), base));

            return None;
        }

        let Ok(value) = u64::from_str_radix(digits, base as u32) else {
            self.diagnostics
                .add(IntegerLiteralTooLarge::new(self.span_from(start)));

            return None;
        };

        Some(Token::Literal(
            self.span_from(start),
            Literal::Integer(value),
        ))
    }

    fn read_string(&mut self) -> Option<Token> {
        let start = self.cursor.pos();

        self.cursor.advance();

        let mut value = String::new();

        loop {
            let character = self.cursor.bump();

            match character {
                None => {
                    self.diagnostics.add(UnexpectedToken::new(
                        self.span_from(start),
                        "\"",
                        Token::Eof.to_string(),
                    ));

                    return None;
                }
                Some('"') => break,
                Some('\\') => value.push(self.read_escape_sequence()?),
                Some(c) => value.push(c),
            }
        }

        Some(Token::Literal(
            self.span_from(start),
            Literal::String(self.pool.insert_string(value)),
        ))
    }

    fn read_character(&mut self) -> Option<Token> {
        let start = self.cursor.pos();

        self.cursor.advance();

        let character = self.cursor.bump();

        let value = match character {
            None => {
                self.diagnostics.add(UnexpectedToken::new(
                    self.span_from(start),
                    "'",
                    Token::Eof.to_string(),
                ));

                return None;
            }
            Some('\'') => {
                self.diagnostics
                    .add(EmptyCharacterLiteral::new(self.span_from(start)));

                return None;
            }
            Some('\\') => self.read_escape_sequence()?,
            Some(c) => c,
        };

        if !self.cursor.match_char('\'') {
            let current = self.cursor.current();

            self.diagnostics.add(UnexpectedToken::new(
                self.span_from(start),
                "'",
                current
                    .map(|c| c.to_string())
                    .unwrap_or(Token::Eof.to_string()),
            ));

            return None;
        }

        Some(Token::Literal(
            self.span_from(start),
            Literal::Character(value),
        ))
    }

    fn next_token(&mut self) -> Token {
        let current = self.cursor.current();

        match current {
            None => Token::Eof,
            Some(character) => {
                if character.is_alphabetic() {
                    return self.read_word();
                }

                if character.is_ascii_digit() {
                    return self.read_number().unwrap_or(Token::Invalid);
                }

                match character {
                    '"' => self.read_string(),
                    '\'' => self.read_character(),
                    _ => self.read_symbol(),
                }
                .unwrap_or(Token::Invalid)
            }
        }
    }
}
