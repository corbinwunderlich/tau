use alloc::boxed::Box;
use core::fmt;

use phf::phf_map;

use crate::{
    lexer::{Cursor, pool},
    source,
};

pub type TokenStream = Box<[Token]>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Keyword(source::Span, Keyword),
    Symbol(source::Span, Symbol),
    Literal(source::Span, Literal),

    Identifier(source::Span, pool::Index),
    Type(source::Span, pool::Index),

    Eof,
    Invalid,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keyword(_, keyword) => keyword.fmt(f),
            Self::Symbol(_, symbol) => symbol.fmt(f),
            Self::Literal(_, literal) => literal.fmt(f),
            Self::Identifier(..) => f.write_str("identifier"),
            Self::Type(..) => f.write_str("type"),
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

                for symbol in SYMBOLS {
                    if !cursor.match_str(symbol.0) {
                        continue;
                    }

                    return Some(symbol.1);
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
