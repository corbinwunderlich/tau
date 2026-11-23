use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::{fmt, result};

use crate::{
    lexer::{
        cursor::Cursor,
        pool::Pool,
        token::{Keyword, Literal, Symbol, Token, TokenStream},
    },
    source,
};

mod cursor;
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

#[derive(Default, Debug, thiserror::Error)]
pub enum Error {
    #[error("bad escape sequence")]
    BadEscapeSequence,
    #[error("unterminated escape sequence")]
    UnterminatedEscapeSequence,
    #[error("invalid hex escape sequence")]
    InvalidHexEscapeSequence,
    #[error("bad {0} integer literal")]
    BadIntegerLiteral(Base),
    #[error("integer literal is too large")]
    IntegerLiteralTooLarge,
    #[error("empty character literal")]
    EmptyCharacterLiteral,
    #[error("expected {expected}, found {found}")]
    UnexpectedToken {
        expected: &'static str,
        found: String,
    },
    #[default]
    #[error("invalid token")]
    InvalidToken,
}

type Result<T> = result::Result<T, Error>;

pub struct Lexer<'src> {
    pub source_entry: &'src source::Entry,

    pool: Pool,
    cursor: Cursor<'src>,
}

impl<'src> Lexer<'src> {
    pub fn new(source_entry: &'src source::Entry) -> Self {
        Self {
            source_entry,

            pool: Pool::new(),
            cursor: Cursor::new(source_entry),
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
        source::Span {
            start,
            end: self.cursor.pos(),
        }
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
        let character = self.cursor.bump();

        match character {
            None => Err(Error::UnterminatedEscapeSequence),
            Some('0') => Ok('\0'),
            Some('n') => Ok('\n'),
            Some('t') => Ok('\t'),
            Some('r') => Ok('\r'),
            Some('\\') => Ok('\\'),
            Some('\'') => Ok('\''),
            Some('"') => Ok('"'),
            Some('x') => {
                let digits = self.cursor.take(2);
                let value =
                    u8::from_str_radix(digits, 16).map_err(|_| Error::InvalidHexEscapeSequence)?;

                Ok(char::from(value))
            }
            _ => Err(Error::BadEscapeSequence),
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

    fn read_symbol(&mut self) -> Result<Token> {
        let start = self.cursor.pos();

        match Symbol::lookup(&mut self.cursor) {
            Some(symbol) => Ok(Token::Symbol(self.span_from(start), symbol)),
            None => Err(Error::InvalidToken),
        }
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
            return Err(Error::BadIntegerLiteral(base));
        }

        if self.cursor.current().is_some_and(|c| c.is_alphanumeric()) {
            self.cursor.take_while(|c| c.is_alphanumeric());

            return Err(Error::BadIntegerLiteral(base));
        }

        let value =
            u64::from_str_radix(digits, base as u32).map_err(|_| Error::IntegerLiteralTooLarge)?;

        Ok(Token::Literal(
            self.span_from(start),
            Literal::Integer(value),
        ))
    }

    fn read_string(&mut self) -> Result<Token> {
        let start = self.cursor.pos();

        self.cursor.advance();

        let mut value = String::new();

        loop {
            let character = self.cursor.bump();

            match character {
                None => {
                    return Err(Error::UnexpectedToken {
                        expected: "\"",
                        found: Token::Eof.to_string(),
                    });
                }
                Some('"') => break,
                Some('\\') => value.push(self.read_escape_sequence()?),
                Some(c) => value.push(c),
            }
        }

        Ok(Token::Literal(
            self.span_from(start),
            Literal::String(self.pool.insert_string(value)),
        ))
    }

    fn read_character(&mut self) -> Result<Token> {
        let start = self.cursor.pos();

        self.cursor.advance();

        let character = self.cursor.bump();

        let value = match character {
            None => {
                return Err(Error::UnexpectedToken {
                    expected: "'",
                    found: Token::Eof.to_string(),
                });
            }
            Some('\'') => return Err(Error::EmptyCharacterLiteral),
            Some('\\') => self.read_escape_sequence()?,
            Some(c) => c,
        };

        if !self.cursor.match_char('\'') {
            let current = self.cursor.current();

            return Err(Error::UnexpectedToken {
                expected: "'",
                found: current
                    .map(|c| c.to_string())
                    .unwrap_or(Token::Eof.to_string()),
            });
        }

        Ok(Token::Literal(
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
