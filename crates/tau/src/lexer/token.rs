use core::fmt;

use crate::{
    lexer::{
        Cursor,
        pool::{self, Pool},
    },
    source::{self, Spanned},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Func,
    Var,
    Return,
    If,
    Else,
    While,
    True,
    False,
    And,
    Or,
    Not,

    Semicolon,
    Comma,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Equals,
    Plus,
    Minus,
    Asterisk,
    ForwardSlash,
    Percent,
    DoubleAsterisk,
    DoubleEquals,
    NotEquals,
    LessThan,
    GreaterThan,
    LessThanEquals,
    GreaterThanEquals,

    Identifier(pool::Index),
    Type(pool::Index),

    String(pool::Index),
    Integer(u64),

    Eof,
    Invalid,
}

impl Token {
    #[must_use]
    pub const fn spanned(self, span: source::Span) -> Spanned<Self> {
        Spanned(self, span)
    }

    #[must_use]
    pub const fn lexeme(&self) -> &'static str {
        match self {
            Self::Func => "func",
            Self::Var => "var",
            Self::Return => "return",
            Self::If => "if",
            Self::Else => "else",
            Self::While => "while",
            Self::True => "true",
            Self::False => "false",
            Self::And => "and",
            Self::Or => "or",
            Self::Not => "not",

            Self::Semicolon => ";",
            Self::Comma => ",",
            Self::LeftParen => "(",
            Self::RightParen => ")",
            Self::LeftBrace => "{",
            Self::RightBrace => "}",
            Self::Equals => "=",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Asterisk => "*",
            Self::ForwardSlash => "/",
            Self::Percent => "%",
            Self::DoubleAsterisk => "**",
            Self::DoubleEquals => "==",
            Self::NotEquals => "!=",
            Self::LessThan => "<",
            Self::GreaterThan => ">",
            Self::LessThanEquals => "<=",
            Self::GreaterThanEquals => ">=",

            Self::Identifier(_)
            | Self::Type(_)
            | Self::String(_)
            | Self::Integer(_)
            | Self::Eof
            | Self::Invalid => "",
        }
    }

    #[must_use]
    pub fn keyword(identifier: &str) -> Option<Self> {
        const KEYWORDS: &[Token] = &[
            Token::Func,
            Token::Var,
            Token::Return,
            Token::If,
            Token::Else,
            Token::While,
            Token::True,
            Token::False,
            Token::And,
            Token::Or,
            Token::Not,
        ];

        KEYWORDS.iter().copied().find(|keyword| {
            debug_assert_ne!(keyword.lexeme(), "");

            keyword.lexeme() == identifier
        })
    }

    pub fn symbol(cursor: &mut Cursor) -> Option<Self> {
        const SYMBOLS: &[Token] = &[
            Token::DoubleAsterisk,
            Token::DoubleEquals,
            Token::NotEquals,
            Token::LessThanEquals,
            Token::GreaterThanEquals,
            Token::Semicolon,
            Token::Comma,
            Token::LeftParen,
            Token::RightParen,
            Token::LeftBrace,
            Token::RightBrace,
            Token::Equals,
            Token::Plus,
            Token::Minus,
            Token::Asterisk,
            Token::ForwardSlash,
            Token::Percent,
            Token::LessThan,
            Token::GreaterThan,
        ];

        const _: () = {
            let mut i = 1;

            while i < SYMBOLS.len() {
                assert!(SYMBOLS[i - 1].lexeme().len() >= SYMBOLS[i].lexeme().len());

                i += 1;
            }
        };

        SYMBOLS
            .iter()
            .find(|symbol| {
                debug_assert_ne!(symbol.lexeme(), "");

                cursor.match_str(symbol.lexeme())
            })
            .copied()
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let lexeme = self.lexeme()
            && !lexeme.is_empty()
        {
            return write!(f, "`{lexeme}`");
        }

        f.write_str(match self {
            Self::Identifier(_) => "an identifier",
            Self::Type(_) => "a type",

            Self::String(_) => "a string literal",
            Self::Integer(_) => "an integer literal",

            Self::Eof => "the end of the file",
            _ => "an invalid token",
        })
    }
}

pub struct Dump<'a> {
    tokens: &'a [Spanned<Token>],
    pool: &'a Pool<pool::Resolved<'a>>,
}

impl<'a> Dump<'a> {
    #[must_use]
    pub const fn new(tokens: &'a [Spanned<Token>], pool: &'a Pool<pool::Resolved>) -> Self {
        Self { tokens, pool }
    }
}

impl fmt::Display for Dump<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for Spanned(token, span) in self.tokens {
            write!(f, "{}..{} ", span.start.offset, span.end.offset)?;

            match token {
                Token::String(index) => {
                    writeln!(f, "String({:?})", self.pool.resolve(*index))?;
                }
                Token::Identifier(index) => {
                    writeln!(f, "Identifier({:?})", self.pool.resolve(*index))?;
                }
                Token::Type(index) => {
                    writeln!(f, "Type({:?})", self.pool.resolve(*index))?;
                }
                other => writeln!(f, "{other:?}")?,
            }
        }

        Ok(())
    }
}
