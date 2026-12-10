mod common;

use expect_test::expect;
use indoc::indoc;
use tau::lexer::token::Dump;

use crate::common::lex;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (pool, diagnostics, tokens) = lex(text);
    format!("{}---\n{}", Dump::new(&tokens, &pool), diagnostics)
}

#[test]
fn string_literal() {
    expect![
        r#"
        0..6 String("test")
        6..6 Eof
        ---
        "#
    ]
    .assert_eq(&dump(r#""test""#));

    expect![
        r#"
        0..8 String("test\"")
        8..8 Eof
        ---
        "#
    ]
    .assert_eq(&dump(r#""test\"""#));

    expect![
        r#"
        0..4 String("\0")
        5..9 String("\n")
        10..14 String("\t")
        15..19 String("\r")
        20..24 String("\\")
        25..29 String("\"")
        29..29 Eof
        ---
        "#
    ]
    .assert_eq(&dump(r#""\0" "\n" "\t" "\r" "\\" "\"""#));

    expect![
        "
        0..4 Invalid
        4..4 Eof
        ---
        error[bad_escape_sequence] @ 0..4: bad escape sequence
        "
    ]
    .assert_eq(&dump(r#""\f""#));

    expect![
        r#"
        0..6 String("*")
        6..6 Eof
        ---
        "#
    ]
    .assert_eq(&dump(r#""\x2a""#));

    expect![
        "
        0..2 Invalid
        2..2 Eof
        ---
        error[unterminated_escape_sequence] @ 0..2: unterminated escape sequence
        "
    ]
    .assert_eq(&dump(r#""\"#));

    expect![
        "
        0..6 Invalid
        6..6 Eof
        ---
        error[invalid_hex_escape_sequence] @ 0..6: invalid hex escape sequence
        "
    ]
    .assert_eq(&dump(r#""\xfg""#));

    expect![
        r#"
        0..5 Invalid
        5..5 Eof
        ---
        error[unterminated_string] @ 0..5: expected terminating `"`, found the end of the file
        "#
    ]
    .assert_eq(&dump(r#""test"#));
}

#[test]
fn integer_literal() {
    expect![
        "
        0..3 Integer(358)
        3..3 Eof
        ---
        "
    ]
    .assert_eq(&dump("358"));

    expect![
        "
        0..4 Integer(358)
        4..4 Eof
        ---
        "
    ]
    .assert_eq(&dump("0358"));

    expect![
        "
        0..8 Integer(37)
        8..8 Eof
        ---
        "
    ]
    .assert_eq(&dump("0b100101"));

    expect![
        "
        0..5 Integer(417)
        5..5 Eof
        ---
        "
    ]
    .assert_eq(&dump("0o641"));

    expect![
        "
        0..6 Integer(11129)
        6..6 Eof
        ---
        "
    ]
    .assert_eq(&dump("0x2b79"));

    expect![
        "
        0..2 Invalid
        2..2 Eof
        ---
        error[bad_integer_literal] @ 0..2: bad hex integer literal
        "
    ]
    .assert_eq(&dump("0x"));

    expect![
        "
        0..5 Invalid
        5..5 Eof
        ---
        error[bad_integer_literal] @ 0..5: bad hex integer literal
        "
    ]
    .assert_eq(&dump("0xZzz"));

    expect![
        "
        0..5 Invalid
        5..5 Eof
        ---
        error[bad_integer_literal] @ 0..5: bad decimal integer literal
        "
    ]
    .assert_eq(&dump("11abc"));

    expect![
        "
        0..19 Invalid
        19..19 Eof
        ---
        error[integer_literal_too_large] @ 0..19: integer literal is too large
        "
    ]
    .assert_eq(&dump("0x10000000000000000"));
}

#[test]
fn word() {
    expect![
        r#"
        0..10 Identifier("test_ident")
        10..10 Eof
        ---
        "#
    ]
    .assert_eq(&dump("test_ident"));

    expect![
        r#"
        0..9 Type("Test_Type")
        9..9 Eof
        ---
        "#
    ]
    .assert_eq(&dump("Test_Type"));

    expect![
        "
        0..4 Func
        4..4 Eof
        ---
        "
    ]
    .assert_eq(&dump("func"));
}

#[test]
fn symbol() {
    expect![
        "
        0..1 Plus
        1..2 Minus
        2..3 Asterisk
        3..4 ForwardSlash
        4..4 Eof
        ---
        "
    ]
    .assert_eq(&dump("+-*/"));

    expect![
        "
        0..1 Invalid
        1..1 Eof
        ---
        error[invalid_token] @ 0..1: invalid token
        "
    ]
    .assert_eq(&dump("~"));
}

#[test]
fn skip() {
    expect![
        "
        4..4 Eof
        ---
        "
    ]
    .assert_eq(&dump("    "));

    expect![
        "
        33..33 Eof
        ---
        "
    ]
    .assert_eq(&dump(indoc! {"
        # first comment
        # second comment
    "}));
}
