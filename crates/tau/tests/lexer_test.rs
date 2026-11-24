mod common;

use assert2::{assert, check};
use indoc::indoc;

use tau::{
    lexer::token::{Keyword, Literal, Symbol, Token},
    source,
};

#[test]
fn lex_string_literal() {
    let (pool, diagnostics, tokens) = common::lex(r#""test""#);

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::String(index)) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(6)
        }
    );
    check!(pool.resolve_string(&index) == "test");

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_string_literal_with_escaped_double_quote() {
    let (pool, diagnostics, tokens) = common::lex(r#""test\"""#);

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::String(index)) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(8)
        }
    );
    check!(pool.resolve_string(&index) == r#"test""#);

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_empty_chraracter_literal() {
    let (_, diagnostics, tokens) = common::lex("''");

    check!(diagnostics.count() == 1);

    assert!(tokens.len() == 2);

    check!(tokens[0] == Token::Invalid);
    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_basic_character_literal() {
    let (_, diagnostics, tokens) = common::lex("'a'");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Character('a')) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(3)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_character_literal_with_escaped_single_quote() {
    let (_, diagnostics, tokens) = common::lex("'\\''");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Character('\'')) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(4)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_character_literal_with_escaped_newline() {
    let (_, diagnostics, tokens) = common::lex("'\\n'");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Character('\n')) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(4)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_character_literal_with_hex_code() {
    let (_, diagnostics, tokens) = common::lex("'\\x2a'");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Character('\x2a')) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(6)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_decimal_integer_literal() {
    let (_, diagnostics, tokens) = common::lex("358");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Integer(358)) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(3)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_binary_integer_literal() {
    let (_, diagnostics, tokens) = common::lex("0b100101");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Integer(0b100101)) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(8)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_octal_integer_literal() {
    let (_, diagnostics, tokens) = common::lex("0o641");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Integer(0o641)) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(5)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_hex_integer_literal() {
    let (_, diagnostics, tokens) = common::lex("0x2b79");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Literal(span, Literal::Integer(0x2b79)) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(6)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_identifier() {
    let (pool, diagnostics, tokens) = common::lex("testident");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Identifier(span, index) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(9)
        }
    );
    check!(pool.resolve_identifier(&index) == "testident");

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_type() {
    let (pool, diagnostics, tokens) = common::lex("Int");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Type(span, index) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(3)
        }
    );
    check!(pool.resolve_identifier(&index) == "Int");

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_keyword() {
    let (_, diagnostics, tokens) = common::lex("func");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Keyword(span, Keyword::Func) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(4)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lex_literal_token() {
    let (_, diagnostics, tokens) = common::lex("/");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 2);

    assert!(let Token::Symbol(span, Symbol::ForwardSlash) = tokens[0]);
    check!(
        span == source::Span {
            start: source::Pos::new(0),
            end: source::Pos::new(1)
        }
    );

    check!(tokens[1] == Token::Eof);
}

#[test]
fn lexer_skips_whitespace() {
    let (_, diagnostics, tokens) = common::lex("     ");

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 1);
    check!(tokens[0] == Token::Eof);
}

#[test]
fn lexer_skips_comments() {
    let (_, diagnostics, tokens) = common::lex(indoc! {"
        # first comment
        # second comment
    "});

    check!(diagnostics.count() == 0);

    assert!(tokens.len() == 1);
    check!(tokens[0] == Token::Eof);
}
