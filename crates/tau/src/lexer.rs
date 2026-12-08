use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use crate::{
    diagnostics::{DiagnosticEngine, TooManyErrors, UnspannedDiagnostic},
    lexer::{
        cursor::Cursor,
        diagnostics::{
            BadEscapeSequence, BadIntegerLiteral, HexEscapeSequenceTooLarge,
            IntegerLiteralTooLarge, InvalidHexEscapeSequence, InvalidToken, UnexpectedToken,
            UnterminatedEscapeSequence,
        },
        pool::Pool,
        token::{Token, TokenStream},
    },
    source::{self, Spanned},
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

pub struct Lexer<'src, 'd, 'diag> {
    cursor: Cursor<'src>,
    pool: Pool<pool::Lexing>,

    diags: &'d mut DiagnosticEngine<'diag>,
}

type Result<'diag, T> = core::result::Result<T, &'diag mut dyn UnspannedDiagnostic>;

impl<'src, 'd, 'diag> Lexer<'src, 'd, 'diag> {
    pub fn new(
        source_entry: &'src source::Entry,
        diagnostics: &'d mut DiagnosticEngine<'diag>,
    ) -> Self {
        Self {
            cursor: Cursor::new(source_entry),
            pool: Pool::new(),

            diags: diagnostics,
        }
    }

    #[must_use]
    pub fn lex(mut self) -> (TokenStream, Pool<pool::Resolved>) {
        let mut tokens: Vec<Spanned<Token>> = Vec::new();

        loop {
            self.skip_trivia();

            let Ok(token) = self.next_token() else {
                tokens.push(Token::Eof.spanned(source::Span::default()));

                break;
            };

            tokens.push(token);

            if token.0 == Token::Eof {
                break;
            }
        }

        (tokens.into_boxed_slice(), self.pool.resolve())
    }

    const fn span_from(&self, start: source::Pos) -> source::Span {
        source::Span::new(start, self.cursor.pos())
    }

    fn skip_trivia(&mut self) {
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

    fn read_escape_sequence(&mut self) -> Result<'diag, char> {
        let character = self.cursor.bump();

        match character {
            None => Err(self.diags.create(UnterminatedEscapeSequence::new())),
            Some('0') => Ok('\0'),
            Some('n') => Ok('\n'),
            Some('t') => Ok('\t'),
            Some('r') => Ok('\r'),
            Some('\\') => Ok('\\'),
            Some('"') => Ok('"'),
            Some('x') => {
                let digits = self.cursor.take(2);

                if digits.starts_with('+') {
                    return Err(self.diags.create(InvalidHexEscapeSequence::new()));
                }

                let Ok(value) = u8::from_str_radix(digits, 16) else {
                    return Err(self.diags.create(InvalidHexEscapeSequence::new()));
                };

                if value > i8::MAX as u8 {
                    return Err(self.diags.create(HexEscapeSequenceTooLarge::new()));
                }

                Ok(char::from(value))
            }
            _ => Err(self.diags.create(BadEscapeSequence::new())),
        }
    }

    fn read_word(&mut self) -> Token {
        let word = self.cursor.take_while(char::is_alphanumeric);

        if word.chars().next().is_some_and(char::is_uppercase) {
            let index = self.pool.insert(word);

            return Token::Type(index);
        }

        if let Some(keyword) = Token::keyword(word) {
            return keyword;
        }

        let index = self.pool.insert(word);

        Token::Identifier(index)
    }

    fn read_symbol(&mut self) -> Result<'diag, Token> {
        let Some(token) = Token::symbol(&mut self.cursor) else {
            self.cursor.advance();

            return Err(self.diags.create(InvalidToken::new()));
        };

        Ok(token)
    }

    fn read_number(&mut self) -> Result<'diag, Token> {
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
            return Err(self.diags.create(BadIntegerLiteral::new(base)));
        }

        if self.cursor.current().is_some_and(char::is_alphanumeric) {
            self.cursor.take_while(char::is_alphanumeric);

            return Err(self.diags.create(BadIntegerLiteral::new(base)));
        }

        let Ok(value) = u64::from_str_radix(digits, base as u32) else {
            return Err(self.diags.create(IntegerLiteralTooLarge::new()));
        };

        Ok(Token::Integer(value))
    }

    fn read_string(&mut self) -> Result<'diag, Token> {
        self.cursor.advance();

        let mut value = String::new();

        loop {
            let character = self.cursor.bump();

            match character {
                None => {
                    return Err(self
                        .diags
                        .create(UnexpectedToken::new("\"", Token::Eof.to_string())));
                }
                Some('"') => break,
                Some('\\') => self.read_escape_sequence(),
                Some(c) => Ok(c),
            }
            .inspect(|c| value.push(*c))
            .inspect_err(|_| {
                self.cursor.take_past('"');
            })?;
        }

        Ok(Token::String(self.pool.insert(value)))
    }

    fn next_token(&mut self) -> core::result::Result<Spanned<Token>, TooManyErrors> {
        let current = self.cursor.current();

        let start = self.cursor.pos();

        let token = match current {
            None => Ok(Token::Eof),
            Some(c) if c.is_alphabetic() => Ok(self.read_word()),
            Some(c) if c.is_ascii_digit() => self.read_number(),
            Some('"') => self.read_string(),
            Some(_) => self.read_symbol(),
        };

        let span = self.span_from(start);

        Ok(match token {
            Ok(token) => token,
            Err(diag) => {
                diag.attach_span(span);

                match self.diags.emit(diag) {
                    Ok(()) => Token::Invalid,
                    Err(TooManyErrors) => return Err(TooManyErrors),
                }
            }
        }
        .spanned(span))
    }
}
