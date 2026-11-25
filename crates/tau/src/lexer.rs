use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use crate::{
    diagnostics::{Diagnostic, Diagnostics},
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

type Result<T> = core::result::Result<T, Box<dyn Diagnostic>>;

impl<'src, 'diag> Lexer<'src, 'diag> {
    pub fn new(source_entry: &'src source::Entry, diagnostics: &'diag mut Diagnostics) -> Self {
        Self {
            cursor: Cursor::new(source_entry),
            pool: Pool::new(),

            diagnostics,
        }
    }

    pub fn lex(&mut self) -> TokenStream {
        let mut tokens: Vec<(Token, source::Span)> = Vec::new();

        loop {
            self.skip_whitespace_and_tokens();

            let token = self.next_token();

            tokens.push(token);

            if token.0 == Token::Eof {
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

    fn read_escape_sequence(&mut self) -> Result<char> {
        let start = self.cursor.pos();

        let character = self.cursor.bump();

        match character {
            None => Err(UnterminatedEscapeSequence::new(self.span_from(start)).into()),
            Some('0') => Ok('\0'),
            Some('n') => Ok('\n'),
            Some('t') => Ok('\t'),
            Some('r') => Ok('\r'),
            Some('\\') => Ok('\\'),
            Some('\'') => Ok('\''),
            Some('"') => Ok('"'),
            Some('x') => {
                let digits = self.cursor.take(2);

                let Ok(value) = u8::from_str_radix(digits, 16) else {
                    return Err(InvalidHexEscapeSequence::new(self.span_from(start)).into());
                };

                Ok(char::from(value))
            }
            _ => Err(BadEscapeSequence::new(self.span_from(start)).into()),
        }
    }

    fn read_word(&mut self) -> Token {
        let word = self.cursor.take_while(|c| c.is_alphanumeric());

        if word.chars().next().is_some_and(|c| c.is_uppercase()) {
            let index = self.pool.insert_identifier(word);

            return Token::Type(index);
        }

        if let Some(keyword) = Keyword::lookup(word) {
            return Token::Keyword(keyword);
        }

        let index = self.pool.insert_identifier(word);

        Token::Identifier(index)
    }

    fn read_symbol(&mut self) -> Result<Token> {
        let start = self.cursor.pos();

        let Some(symbol) = Symbol::lookup(&mut self.cursor) else {
            return Err(InvalidToken::new(self.span_from(start)).into());
        };

        Ok(Token::Symbol(symbol))
    }

    fn read_number(&mut self) -> Result<Token> {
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
            return Err(BadIntegerLiteral::new(self.span_from(start), base).into());
        }

        if self.cursor.current().is_some_and(|c| c.is_alphanumeric()) {
            self.cursor.take_while(|c| c.is_alphanumeric());

            return Err(BadIntegerLiteral::new(self.span_from(start), base).into());
        }

        let Ok(value) = u64::from_str_radix(digits, base as u32) else {
            return Err(IntegerLiteralTooLarge::new(self.span_from(start)).into());
        };

        Ok(Token::Literal(Literal::Integer(value)))
    }

    fn read_string(&mut self) -> Result<Token> {
        let start = self.cursor.pos();

        self.cursor.advance();

        let mut value = String::new();

        loop {
            let character = self.cursor.bump();

            match character {
                None => {
                    return Err(UnexpectedToken::new(
                        self.span_from(start),
                        "\"",
                        Token::Eof.to_string(),
                    )
                    .into());
                }
                Some('"') => break,
                Some('\\') => value.push(self.read_escape_sequence()?),
                Some(c) => value.push(c),
            }
        }

        Ok(Token::Literal(Literal::String(
            self.pool.insert_string(value),
        )))
    }

    fn read_character(&mut self) -> Result<Token> {
        let start = self.cursor.pos();

        self.cursor.advance();

        let character = self.cursor.bump();

        let value = match character {
            None => {
                return Err(UnexpectedToken::new(
                    self.span_from(start),
                    "'",
                    Token::Eof.to_string(),
                )
                .into());
            }
            Some('\'') => return Err(EmptyCharacterLiteral::new(self.span_from(start)).into()),
            Some('\\') => self.read_escape_sequence()?,
            Some(c) => c,
        };

        if !self.cursor.match_char('\'') {
            let current = self.cursor.current();

            return Err(UnexpectedToken::new(
                self.span_from(start),
                "'",
                current
                    .map(|c| c.to_string())
                    .unwrap_or(Token::Eof.to_string()),
            )
            .into());
        }

        Ok(Token::Literal(Literal::Character(value)))
    }

    fn next_token(&mut self) -> (Token, source::Span) {
        let current = self.cursor.current();

        let start = self.cursor.pos();

        let token = match current {
            None => Ok(Token::Eof),
            Some(c) if c.is_alphabetic() => Ok(self.read_word()),
            Some(c) if c.is_ascii_digit() => self.read_number(),
            Some('"') => self.read_string(),
            Some('\'') => self.read_character(),
            Some(_) => self.read_symbol(),
        }
        .unwrap_or_else(|diagnostic| {
            self.diagnostics.add(diagnostic);

            Token::Invalid
        });

        (token, self.span_from(start))
    }
}
