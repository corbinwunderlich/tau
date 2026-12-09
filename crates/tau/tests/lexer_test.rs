mod common;

use assert2::check;
use indoc::indoc;
use tau::lexer::token::Dump;

use crate::common::lex;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (pool, diagnostics, tokens) = lex(text);

    format!("{}---\n{}", Dump::new(&tokens, &pool), diagnostics)
}

#[test]
fn string_literal() {
    check!(
        dump(r#""test""#)
            == indoc! {r#"
                0..6 String("test")
                6..6 Eof
                ---
            "#}
    );

    check!(
        dump(r#""test\"""#)
            == indoc! {r#"
                0..8 String("test\"")
                8..8 Eof
                ---
            "#}
    );

    check!(
        dump(r#""\0" "\n" "\t" "\r" "\\" "\"""#)
            == indoc! {r#"
                0..4 String("\0")
                5..9 String("\n")
                10..14 String("\t")
                15..19 String("\r")
                20..24 String("\\")
                25..29 String("\"")
                29..29 Eof
                ---
            "#}
    );

    check!(
        dump(r#""\f""#)
            == indoc! {r#"
                0..4 Invalid
                4..4 Eof
                ---
                error[bad_escape_sequence] @ 0..4: bad escape sequence
            "#}
    );

    check!(
        dump(r#""\x2a""#)
            == indoc! {r#"
                0..6 String("*")
                6..6 Eof
                ---
            "#}
    );

    check!(
        dump(r#""\"#)
            == indoc! {r#"
                0..2 Invalid
                2..2 Eof
                ---
                error[unterminated_escape_sequence] @ 0..2: unterminated escape sequence
            "#}
    );

    check!(
        dump(r#""\xfg""#)
            == indoc! {r#"
                0..6 Invalid
                6..6 Eof
                ---
                error[invalid_hex_escape_sequence] @ 0..6: invalid hex escape sequence
            "#}
    );

    check!(
        dump(r#""test"#)
            == indoc! {r#"
                0..5 Invalid
                5..5 Eof
                ---
                error[unterminated_string] @ 0..5: expected terminating `"`, found the end of the file
            "#}
    );
}

#[test]
fn integer_literal() {
    check!(
        dump("358")
            == indoc! {r#"
                0..3 Integer(358)
                3..3 Eof
                ---
            "#}
    );

    check!(
        dump("0358")
            == indoc! {r#"
                0..4 Integer(358)
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump("0b100101")
            == indoc! {r#"
                0..8 Integer(37)
                8..8 Eof
                ---
            "#}
    );

    check!(
        dump("0o641")
            == indoc! {r#"
                0..5 Integer(417)
                5..5 Eof
                ---
            "#}
    );

    check!(
        dump("0x2b79")
            == indoc! {r#"
                0..6 Integer(11129)
                6..6 Eof
                ---
            "#}
    );

    check!(
        dump("0x")
            == indoc! {r#"
                0..2 Invalid
                2..2 Eof
                ---
                error[bad_integer_literal] @ 0..2: bad hex integer literal
            "#}
    );

    check!(
        dump("0xZzz")
            == indoc! {r#"
                0..5 Invalid
                5..5 Eof
                ---
                error[bad_integer_literal] @ 0..5: bad hex integer literal
            "#}
    );

    check!(
        dump("11abc")
            == indoc! {r#"
                0..5 Invalid
                5..5 Eof
                ---
                error[bad_integer_literal] @ 0..5: bad decimal integer literal
            "#}
    );

    check!(
        dump("0x10000000000000000")
            == indoc! {r#"
                0..19 Invalid
                19..19 Eof
                ---
                error[integer_literal_too_large] @ 0..19: integer literal is too large
            "#}
    );
}

#[test]
fn word() {
    check!(
        dump("test_ident")
            == indoc! {r#"
                0..10 Identifier("test_ident")
                10..10 Eof
                ---
            "#}
    );

    check!(
        dump("Test_Type")
            == indoc! {r#"
                0..9 Type("Test_Type")
                9..9 Eof
                ---
            "#}
    );

    check!(
        dump("func")
            == indoc! {r#"
                0..4 Func
                4..4 Eof
                ---
            "#}
    );
}

#[test]
fn symbol() {
    check!(
        dump("+-*/")
            == indoc! {r#"
                0..1 Plus
                1..2 Minus
                2..3 Asterisk
                3..4 ForwardSlash
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump("~")
            == indoc! {r#"
                0..1 Invalid
                1..1 Eof
                ---
                error[invalid_token] @ 0..1: invalid token
            "#}
    );
}

#[test]
fn skip() {
    check!(
        dump("    ")
            == indoc! {r#"
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump(indoc! {r#"
            # first comment
            # second comment
        "#}) == indoc! {r#"
            33..33 Eof
            ---
        "#}
    );
}
