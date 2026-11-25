mod common;

use assert2::check;
use indoc::indoc;

use crate::common::dump;

#[test]
fn string_literal() {
    check!(
        dump(r#""test""#)
            == indoc! {r#"
                0..6 Literal(String("test"))
                6..6 Eof
                ---
            "#}
    );

    check!(
        dump(r#""test\"""#)
            == indoc! {r#"
                0..8 Literal(String("test\""))
                8..8 Eof
                ---
            "#}
    );

    check!(
        dump(r#""test"#)
            == indoc! {r#"
                0..5 Invalid
                5..5 Eof
                ---
                error @ 0..5: expected `"`, found end of file
            "#}
    );
}

#[test]
fn chraracter_literal() {
    check!(
        dump("'a'")
            == indoc! {r#"
                0..3 Literal(Character('a'))
                3..3 Eof
                ---
            "#}
    );

    check!(
        dump(r#"'\"#)
            == indoc! {r#"
                0..2 Invalid
                2..2 Eof
                ---
                error @ 0..2: expected `'`, found end of file
            "#}
    );

    check!(
        dump(r#"'\''"#)
            == indoc! {r#"
                0..4 Literal(Character('\''))
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump(r#"'\0' '\n' '\t' '\r' '\\' '\"'"#)
            == indoc! {r#"
                0..4 Literal(Character('\0'))
                5..9 Literal(Character('\n'))
                10..14 Literal(Character('\t'))
                15..19 Literal(Character('\r'))
                20..24 Literal(Character('\\'))
                25..29 Literal(Character('"'))
                29..29 Eof
                ---
            "#}
    );

    check!(
        dump(r#"'\f'"#)
            == indoc! {r#"
                0..4 Invalid
                4..4 Eof
                ---
                error @ 0..4: bad escape sequence
            "#}
    );

    check!(
        dump(r#"'\x2a'"#)
            == indoc! {r#"
                0..6 Literal(Character('*'))
                6..6 Eof
                ---
            "#}
    );

    check!(
        dump(r#"'\xfg'"#)
            == indoc! {r#"
                0..6 Invalid
                6..6 Eof
                ---
                error @ 0..6: invalid hex escape sequence
            "#}
    );

    check!(
        dump("'")
            == indoc! {r#"
                0..1 Invalid
                1..1 Eof
                ---
                error @ 0..1: expected `'`, found end of file
            "#}
    );

    check!(
        dump("''")
            == indoc! {r#"
                0..2 Invalid
                2..2 Eof
                ---
                error @ 0..2: empty character literal
            "#}
    );
}

#[test]
fn integer_literal() {
    check!(
        dump("358")
            == indoc! {r#"
                0..3 Literal(Integer(358))
                3..3 Eof
                ---
            "#}
    );

    check!(
        dump("0358")
            == indoc! {r#"
                0..4 Literal(Integer(358))
                4..4 Eof
                ---
            "#}
    );

    check!(
        dump("0b100101")
            == indoc! {r#"
                0..8 Literal(Integer(37))
                8..8 Eof
                ---
            "#}
    );

    check!(
        dump("0o641")
            == indoc! {r#"
                0..5 Literal(Integer(417))
                5..5 Eof
                ---
            "#}
    );

    check!(
        dump("0x2b79")
            == indoc! {r#"
                0..6 Literal(Integer(11129))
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
                error @ 0..2: bad hex integer literal
            "#}
    );

    check!(
        dump("11abc")
            == indoc! {r#"
                0..5 Invalid
                5..5 Eof
                ---
                error @ 0..5: bad decimal integer literal
            "#}
    );

    check!(
        dump("0x10000000000000000")
            == indoc! {r#"
                0..19 Invalid
                19..19 Eof
                ---
                error @ 0..19: integer literal is too large
            "#}
    );
}

#[test]
fn word() {
    check!(
        dump("testident")
            == indoc! {r#"
                0..9 Identifier("testident")
                9..9 Eof
                ---
            "#}
    );

    check!(
        dump("Int")
            == indoc! {r#"
                0..3 Type("Int")
                3..3 Eof
                ---
            "#}
    );

    check!(
        dump("func")
            == indoc! {r#"
                0..4 Keyword(Func)
                4..4 Eof
                ---
            "#}
    );
}

#[test]
fn symbol() {
    check!(
        dump("/")
            == indoc! {r#"
                0..1 Symbol(ForwardSlash)
                1..1 Eof
                ---
            "#}
    );

    check!(
        dump("$")
            == indoc! {r#"
                0..1 Invalid
                1..1 Eof
                ---
                error @ 0..1: invalid token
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
