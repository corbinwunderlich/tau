mod common;

use assert2::check;
use indoc::indoc;
use tau::ast::Dump;

use crate::common::parse;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (_, ast, pool, diagnostics) = parse(text);

    format!("{}\n---\n{}", Dump::new(&ast, &pool), diagnostics)
}

#[test]
fn invalid() {
    check!(
        dump("} var i Number")
            == indoc! {"
                (ast (var i Number))
                ---
                error[unexpected_token] @ 0..1: expected expression, found `}`
            "}
    );

    check!(
        dump(&*"$".repeat(20))
            == indoc! {"
                (ast)
                ---
                error[invalid_token] @ 0..1: invalid token
                error[invalid_token] @ 1..2: invalid token
                error[invalid_token] @ 2..3: invalid token
                error[invalid_token] @ 3..4: invalid token
                error[invalid_token] @ 4..5: invalid token
                error[invalid_token] @ 5..6: invalid token
                error[invalid_token] @ 6..7: invalid token
                error[invalid_token] @ 7..8: invalid token
                error[invalid_token] @ 8..9: invalid token
                error[invalid_token] @ 9..10: invalid token
                error[invalid_token] @ 10..11: invalid token
                error[invalid_token] @ 11..12: invalid token
                error[invalid_token] @ 12..13: invalid token
                error[invalid_token] @ 13..14: invalid token
                error[invalid_token] @ 14..15: invalid token
                error[invalid_token] @ 15..16: invalid token
                error[invalid_token] @ 16..17: invalid token
                error[invalid_token] @ 17..18: invalid token
                error[invalid_token] @ 18..19: invalid token
                error[invalid_token] @ 19..20: invalid token
            "}
    );
}

#[test]
fn recurse() {
    check!(
        dump(&*"(".repeat(5000))
            == indoc! {"
                (ast)
                ---
                fatal[max_depth_exceeded] @ 127..128: syntax depth exceeded maximum of 128
            "}
    );
}

#[test]
fn block() {
    check!(
        dump("{}")
            == indoc! {"
                (ast (block))
                ---
            "}
    );

    check!(
        dump("{")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 1..1: expected `}`, found the end of the file
            "}
    );

    check!(
        dump("{1 2}")
            == indoc! {"
                (ast (block (integer 1) (integer 2)))
                ---
            "}
    );
}

#[test]
fn branching() {
    check!(
        dump("if true {}")
            == indoc! {"
                (ast (if (branch if (bool true) then (block))))
                ---
            "}
    );

    check!(
        dump("if 1 {} else if false {} else if 2 {} else {}")
            == indoc! {"
                (ast (if (branch if (integer 1) then (block)) (branch if (bool false) then (block)) (branch if (integer 2) then (block)) else (block)))
                ---
            "}
    );
}

#[test]
fn function_decl() {
    check!(
        dump("func void() {}")
            == indoc! {"
                (ast (func void (block)))
                ---
            "}
    );

    check!(
        dump("func Void() {}")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 5..9: expected an identifier, found a type
            "}
    );

    check!(
        dump("func add(a Number, b Number) Number {}")
            == indoc! {"
                (ast (func add (a Number) (b Number) Number (block)))
                ---
            "}
    );

    check!(
        dump("func add(a number, b Number) Number {}")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 11..17: expected a type, found an identifier
            "}
    );
}

#[test]
fn var_decl() {
    check!(
        dump("var i Number")
            == indoc! {"
                (ast (var i Number))
                ---
            "}
    );

    check!(
        dump("var i Number = 0")
            == indoc! {"
                (ast (var i Number = (integer 0)))
                ---
            "}
    );

    check!(
        dump("var i Number = if 1 { 1 } else { 0 }")
            == indoc! {"
                (ast (var i Number = (if (branch if (integer 1) then (block (integer 1))) else (block (integer 0)))))
                ---
            "}
    );
}

#[test]
fn return_stmt() {
    check!(
        dump("{ return }")
            == indoc! {"
                (ast (block (return)))
                ---
            "}
    );

    check!(
        dump("{;;;;return 0;;;;;;;;}")
            == indoc! {"
                (ast (block (empty) (empty) (empty) (empty) (return (integer 0))))
                ---
            "}
    );

    check!(
        dump("{ return + }")
            == indoc! {"
                (ast (block))
                ---
                error[unexpected_token] @ 9..10: expected expression, found `+`
            "}
    );

    check!(
        dump("{ return $ }")
            == indoc! {"
                (ast (block))
                ---
                error[invalid_token] @ 9..10: invalid token
                error[unexpected_token] @ 9..10: expected expression, found an invalid token
            "}
    );
}

#[test]
fn assignment() {
    check!(
        dump("i = 0")
            == indoc! {"
                (ast (assign (ident i) = (integer 0)))
                ---
            "}
    );
}

#[test]
fn logical() {
    check!(
        dump("true and true and false")
            == indoc! {"
                (ast (and (bool true) (bool true) (bool false)))
                ---
            "}
    );

    check!(
        dump("true or false or true")
            == indoc! {"
                (ast (or (bool true) (bool false) (bool true)))
                ---
            "}
    );

    check!(
        dump("true or false and true")
            == indoc! {"
                (ast)
                ---
                error[cannot_mix_and_or] @ 14..17: `and` and `or` cannot be mixed; use parenthesis
            "}
    );
}

#[test]
fn precedence() {
    check!(
        dump("i = 3 + 4 * 5 % 6 - 8 / 2 / 2 > 10 - 4 - 3 == 7 >= 2 * 3 != 5")
            == indoc! {"
            (ast (assign (ident i) = (!= (>= (== (> (- (+ (integer 3) (% (* (integer 4) (integer 5)) (integer 6))) (/ (/ (integer 8) (integer 2)) (integer 2))) (- (- (integer 10) (integer 4)) (integer 3))) (integer 7)) (* (integer 2) (integer 3))) (integer 5))))
            ---
        "}
    );
}

#[test]
fn unary() {
    check!(
        dump("-1")
            == indoc! {"
                (ast (- (integer 1)))
                ---
            "}
    );

    check!(
        dump("!false")
            == indoc! {"
                (ast (! (bool false)))
                ---
            "}
    );

    check!(
        dump("!-1")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 1..2: expected expression, found `-`
            "}
    );
}

#[test]
fn power() {
    check!(
        dump("2 ** 3")
            == indoc! {"
                (ast (** (integer 2) (integer 3)))
                ---
            "}
    );

    check!(
        dump("2 ** 3 ** 4")
            == indoc! {"
                (ast (** (integer 2) (integer 3) (integer 4)))
                ---
            "}
    );

    check!(
        dump("-2 ** 3")
            == indoc! {"
                (ast (- (integer 2)))
                ---
                error[unexpected_token] @ 3..5: expected expression, found `**`
            "}
    );

    check!(
        dump("(-2) ** 3")
            == indoc! {"
                (ast (** (- (integer 2)) (integer 3)))
                ---
            "}
    );

    check!(
        dump("2 ** -3")
            == indoc! {"
                (ast)
                ---
                error[unexpected_token] @ 5..6: expected expression, found `-`
            "}
    );

    check!(
        dump("2 ** (-3)")
            == indoc! {"
                (ast (** (integer 2) (- (integer 3))))
                ---
            "}
    );
}

#[test]
fn call() {
    check!(
        dump("void()")
            == indoc! {"
                (ast (call (ident void) ()))
                ---
            "}
    );

    check!(
        dump("add(1, 2)")
            == indoc! {"
                (ast (call (ident add) ((integer 1), (integer 2))))
                ---
            "}
    );

    check!(
        dump(r#"(curry)("test")(2)"#)
            == indoc! {"
                (ast (call (ident curry) ((string test)) ((integer 2))))
                ---
            "}
    );
}
