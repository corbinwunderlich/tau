use alloc::boxed::Box;
use core::fmt;

use phf::phf_map;

use crate::{
    lexer::{
        Cursor,
        pool::{self, Pool},
    },
    source,
};

pub type TokenStream = Box<[(Token, source::Span)]>;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Keyword(Keyword),
    Symbol(Symbol),
    Literal(Literal),

    Identifier(pool::Index),
    Type(pool::Index),

    Eof,

    #[default]
    Invalid,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keyword(keyword) => keyword.fmt(f),
            Self::Symbol(symbol) => symbol.fmt(f),
            Self::Literal(literal) => literal.fmt(f),
            Self::Identifier(_) => f.write_str("identifier"),
            Self::Type(_) => f.write_str("type"),
            Self::Eof => f.write_str("end of file"),
            Self::Invalid => f.write_str("invalid token"),
        }
    }
}

macro_rules! define_keywords {
    ($($variant:ident => $str:literal),*,) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Keyword {
            $($variant),*
        }

        impl Keyword {
            pub const fn lexeme(&self) -> &'static str {
                match self {
                    $(Self::$variant => $str),*
                }
            }

            pub fn lookup(identifier: &str) -> Option<Keyword> {
                static KEYWORDS: phf::Map<&'static str, Keyword> = phf_map! {
                    $($str => Keyword::$variant),*
                };

                KEYWORDS.get(identifier).copied()
            }
        }

        impl fmt::Display for Keyword {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self {
                    $(Self::$variant => concat!("`", $str, "`")),*
                })
            }
        }
    }
}

define_keywords! {
    Func => "func",
    Var => "var",
    Return => "return",
}

macro_rules! define_symbols {
    ($($variant:ident => $str:literal),*,) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Symbol {
            $($variant),*
        }

        impl Symbol {
            pub const fn lexeme(&self) -> &'static str {
                match self {
                    $(Self::$variant => $str),*
                }
            }

            pub fn lookup(cursor: &mut Cursor) -> Option<Self> {
                const SYMBOLS: &[(&str, Symbol)] = &[$(($str, Symbol::$variant)),*];

                const _: () = {
                    let mut i = 1;

                    while i < SYMBOLS.len() {
                        assert!(SYMBOLS[i - 1].0.len() >= SYMBOLS[i].0.len());

                        i += 1;
                    }
                };

                for (lexeme, symbol) in SYMBOLS {
                    if !cursor.match_str(lexeme) {
                        continue;
                    }

                    return Some(*symbol);
                }

                None
            }
        }

        impl fmt::Display for Symbol {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self {
                    $(Self::$variant => concat!("`", $str, "`")),*
                })
            }
        }
    };
}

define_symbols! {
    Semicolon => ";",
    Comma => ",",
    LeftParen => "(",
    RightParen => ")",
    LeftBrace => "{",
    RightBrace => "}",
    Equals => "=",
    Plus => "+",
    Minus => "-",
    Asterisk => "*",
    ForwardSlash => "/",
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Literal {
    String(pool::Index),
    Character(char),
    Integer(u64),
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::String(_) => "string literal",
            Self::Character(_) => "character literal",
            Self::Integer(_) => "integer literal",
        })
    }
}

pub struct Dump<'a> {
    tokens: &'a TokenStream,
    pool: &'a Pool,
}

impl<'a> Dump<'a> {
    pub fn new(tokens: &'a TokenStream, pool: &'a Pool) -> Self {
        Self { tokens, pool }
    }
}

impl fmt::Display for Dump<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (token, span) in self.tokens {
            write!(f, "{}..{} ", span.start.offset, span.end.offset)?;

            match token {
                Token::Literal(Literal::String(index)) => {
                    writeln!(f, "Literal(String({:?}))", self.pool.resolve_string(index))?
                }
                Token::Identifier(index) => {
                    writeln!(f, "Identifier({:?})", self.pool.resolve_identifier(index))?;
                }
                Token::Type(index) => {
                    writeln!(f, "Type({:?})", self.pool.resolve_identifier(index))?;
                }
                other => writeln!(f, "{other:?}")?,
            }
        }

        Ok(())
    }
}
