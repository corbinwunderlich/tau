use alloc::string::String;
use bumpalo::Bump;

use crate::{
    diagnostics::{DiagnosticEngine, UnspannedDiagnostic},
    lexer::{
        cursor::Cursor,
        diagnostics::{
            BadBinaryIntegerLiteral, BadDecimalIntegerLiteral, BadEscapeSequence,
            BadHexIntegerLiteral, BadOctalIntegerLiteral, BangUsedInsteadOfNot,
            HexEscapeSequenceTooLarge, IntegerLiteralMissingDigits, IntegerLiteralTooLarge,
            InvalidHexEscapeSequence, InvalidToken, MisplacedUnderscoreInIntegerLiteral,
            UnterminatedEscapeSequence, UnterminatedString,
        },
        pool::Pool,
        token::Token,
    },
    native::NativeDeclaration,
    source::{self, Spanned},
};

mod cursor;
mod diagnostics;
pub mod pool;
pub mod token;

pub trait Lex<'arena> {
    fn next_token(&mut self) -> Spanned<Token>;
    fn pool(self) -> Pool<pool::Resolved<'arena>>;
}

#[derive(Debug, Clone, Copy)]
enum Base {
    Binary = 2,
    Octal = 8,
    Decimal = 10,
    Hex = 16,
}

impl Base {
    const fn radix(self) -> u32 {
        self as u32
    }
}

pub struct Lexer<'arena, 'src, 'd, 'diag> {
    cursor: Cursor<'src>,
    pool: Pool<pool::Lexing<'arena>>,
    string_buffer: String,

    diags: &'d DiagnosticEngine<'diag>,
}

type Result<'diag, T> = core::result::Result<T, &'diag mut dyn UnspannedDiagnostic>;

impl<'arena, 'src, 'd, 'diag> Lexer<'arena, 'src, 'd, 'diag> {
    #[must_use]
    pub fn without_natives(
        source_entry: &'src source::Entry,
        arena: &'arena Bump,
        diagnostics: &'d DiagnosticEngine<'diag>,
    ) -> Self {
        Self::with_pool(source_entry, Pool::new(arena), diagnostics)
    }

    #[must_use]
    pub const fn with_pool(
        source_entry: &'src source::Entry,
        pool: Pool<pool::Lexing<'arena>>,
        diagnostics: &'d DiagnosticEngine<'diag>,
    ) -> Self {
        Self {
            cursor: Cursor::new(source_entry),
            pool,
            string_buffer: String::new(),

            diags: diagnostics,
        }
    }

    #[must_use]
    pub fn with_natives(
        source_entry: &'src source::Entry,
        arena: &'arena Bump,
        natives: impl Into<&'static [NativeDeclaration]>,
        diagnostics: &'d DiagnosticEngine<'diag>,
    ) -> Self {
        Self::with_pool(
            source_entry,
            Pool::with_natives(arena, natives),
            diagnostics,
        )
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
            None => Err(UnterminatedEscapeSequence::new_in(self.diags)),
            Some('0') => Ok('\0'),
            Some('n') => Ok('\n'),
            Some('t') => Ok('\t'),
            Some('r') => Ok('\r'),
            Some('\\') => Ok('\\'),
            Some('"') => Ok('"'),
            Some('x') => {
                let digits = self.cursor.take(2);

                if digits.starts_with('+') {
                    return Err(InvalidHexEscapeSequence::new_in(self.diags));
                }

                let Ok(value) = u8::from_str_radix(digits, 16) else {
                    return Err(InvalidHexEscapeSequence::new_in(self.diags));
                };

                if value > i8::MAX as u8 {
                    return Err(HexEscapeSequenceTooLarge::new_in(self.diags));
                }

                Ok(char::from(value))
            }
            _ => Err(BadEscapeSequence::new_in(self.diags)),
        }
    }

    fn read_word(&mut self) -> Token {
        let word = self
            .cursor
            .take_while(|c| c.is_alphabetic() || c.is_ascii_digit() || c == '_');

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
            let token = self.cursor.bump();

            if token == Some('!') {
                return Err(BangUsedInsteadOfNot::new_in(self.diags));
            }

            return Err(InvalidToken::new_in(self.diags));
        };

        Ok(token)
    }

    fn read_number(&mut self) -> Result<'diag, Token> {
        let base = match (self.cursor.current(), self.cursor.peek()) {
            (Some('0'), Some('x' | 'X')) => {
                self.cursor.advance_by(2);

                Base::Hex
            }
            (Some('0'), Some('o' | 'O')) => {
                self.cursor.advance_by(2);

                Base::Octal
            }
            (Some('0'), Some('b' | 'B')) => {
                self.cursor.advance_by(2);

                Base::Binary
            }
            (_, _) => Base::Decimal,
        };

        let body = self.cursor.take_while(|c| c.is_alphanumeric() || c == '_');

        if body.is_empty() {
            return Err(IntegerLiteralMissingDigits::new_in(self.diags));
        }

        if body.chars().any(|c| c != '_' && !c.is_digit(base.radix())) {
            return Err(match base {
                Base::Decimal => BadDecimalIntegerLiteral::new_in(self.diags),
                Base::Hex => BadHexIntegerLiteral::new_in(self.diags),
                Base::Octal => BadOctalIntegerLiteral::new_in(self.diags),
                Base::Binary => BadBinaryIntegerLiteral::new_in(self.diags),
            });
        }

        if body.split('_').any(str::is_empty) {
            return Err(self
                .diags
                .create(MisplacedUnderscoreInIntegerLiteral::new()));
        }

        let Ok(value) = i64::from_str_radix(&body.replace('_', ""), base.radix()) else {
            return Err(IntegerLiteralTooLarge::new_in(self.diags));
        };

        Ok(Token::Integer(value))
    }

    fn read_string(&mut self) -> Result<'diag, Token> {
        self.cursor.advance();

        self.string_buffer.clear();

        loop {
            let character = self.cursor.bump();

            match character {
                None => {
                    return Err(UnterminatedString::new_in(Token::Eof, self.diags));
                }
                Some('"') => break,
                Some('\\') => self.read_escape_sequence(),
                Some(c) => Ok(c),
            }
            .inspect(|c| self.string_buffer.push(*c))
            .inspect_err(|_| {
                self.cursor.take_past('"');
            })?;
        }

        Ok(Token::String(self.pool.insert(&self.string_buffer)))
    }
}

impl<'arena> Lex<'arena> for Lexer<'arena, '_, '_, '_> {
    fn next_token(&mut self) -> Spanned<Token> {
        if self.diags.is_fatal() {
            return Token::Eof.spanned(self.cursor.span_from(self.cursor.pos()));
        }

        self.skip_trivia();

        let start = self.cursor.pos();

        let Some(current) = self.cursor.current() else {
            return Token::Eof.spanned(self.cursor.span_from(start));
        };

        match current {
            c if c.is_alphabetic() => Ok(self.read_word()),
            c if c.is_ascii_digit() => self.read_number(),
            '"' => self.read_string(),
            _ => self.read_symbol(),
        }
        .map_or_else(
            |diagnostic| {
                let span = self.cursor.span_from(start);

                diagnostic.attach_span(span);
                self.diags.emit(diagnostic);

                if self.diags.is_fatal() {
                    return Token::Eof.spanned(span);
                }

                Token::Invalid.spanned(span)
            },
            |token| token.spanned(self.cursor.span_from(start)),
        )
    }

    fn pool(self) -> Pool<pool::Resolved<'arena>> {
        self.pool.resolve()
    }
}

#[cfg(test)]
pub mod test_utils {
    use std::boxed::Box;

    use super::*;

    pub struct FakeLexer {
        tokens: std::vec::IntoIter<Spanned<Token>>,
        pulls: usize,
    }

    impl FakeLexer {
        #[must_use]
        pub fn new(tokens: std::vec::IntoIter<Spanned<Token>>) -> Self {
            Self { tokens, pulls: 0 }
        }
    }

    impl Lex<'_> for FakeLexer {
        fn next_token(&mut self) -> Spanned<Token> {
            self.pulls += 1;

            self.tokens
                .next()
                .unwrap_or_else(|| Token::Eof.spanned(source::Span::default()))
        }

        fn pool(self) -> Pool<pool::Resolved<'static>> {
            Pool::new(Box::leak(Box::new(Bump::new()))).resolve()
        }
    }
}
