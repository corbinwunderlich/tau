use core::fmt;

use crate::lexer::pool;

enum Token {
    Keyword(Keyword),
    Symbol(Symbol),
    Literal(Literal),

    Identifier(pool::Index),
    Type(pool::Index),

    Eof,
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
        }
    }
}

enum Keyword {
    Func,
    Var,
    Return,
}

impl fmt::Display for Keyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Func => "`func`",
            Self::Var => "`var`",
            Self::Return => "`return`",
        })
    }
}

enum Symbol {
    Semicolon,
    Comma,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Equals,
    Plus,
    Minus,
    Asterisk,
    ForwardSlash,
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Semicolon => "`;`",
            Self::Comma => "`,`",
            Self::LeftParen => "`(`",
            Self::RightParen => "`)`",
            Self::LeftBrace => "`{`",
            Self::RightBrace => "`}`",
            Self::LeftBracket => "`[`",
            Self::RightBracket => "`]`",
            Self::Equals => "`=`",
            Self::Plus => "`+`",
            Self::Minus => "`-`",
            Self::Asterisk => "`*`",
            Self::ForwardSlash => "`/`",
        })
    }
}

enum Literal {
    String(usize),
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

impl From<Keyword> for Token {
    fn from(keyword: Keyword) -> Self {
        Token::Keyword(keyword)
    }
}

impl From<Symbol> for Token {
    fn from(symbol: Symbol) -> Self {
        Token::Symbol(symbol)
    }
}

impl From<Literal> for Token {
    fn from(literal: Literal) -> Self {
        Token::Literal(literal)
    }
}
