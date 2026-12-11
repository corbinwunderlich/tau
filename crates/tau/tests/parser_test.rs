mod common;

use expect_test::expect;
use indoc::indoc;
use tau::ast::Dump;

use crate::common::parse;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (_, ast, pool, diagnostics) = parse(text);
    format!("{}\n---\n{}", Dump::new(&ast, &pool), diagnostics)
}

#[test]
fn invalid() {
    expect![["
        (ast (var i Number))
        ---
        error[unexpected_token] @ 0..1: expected expression, found `}`
    "]]
    .assert_eq(&dump("} var i Number"));

    expect![["
        (ast)
        ---
        error[unexpected_token] @ 0..1: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
        error[unexpected_token] @ 1..2: expected expression, found `}`
    "]]
    .assert_eq(&dump("}} var i Number"));

    expect![["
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
    "]]
    .assert_eq(&dump(&*"$".repeat(20)));
}

#[test]
fn recurse() {
    expect![["
        (ast)
        ---
        fatal[max_depth_exceeded] @ 127..128: syntax depth exceeded maximum of 128
    "]]
    .assert_eq(&dump(&*"(".repeat(5000)));
}

#[test]
fn block() {
    expect![["
        (ast (block))
        ---
    "]]
    .assert_eq(&dump("{}"));

    expect![["
        (ast)
        ---
        error[unexpected_token] @ 1..1: expected `}`, found the end of the file
    "]]
    .assert_eq(&dump("{"));

    expect![["
        (ast (block (integer 1) (integer 2)))
        ---
    "]]
    .assert_eq(&dump("{1 2}"));
}

#[test]
fn branching() {
    expect![["
        (ast (if (branch if (bool true) then (block))))
        ---
    "]]
    .assert_eq(&dump("if true {}"));

    expect![[
        "
        (ast (if (branch if (integer 1) then (block)) (branch if (bool false) then (block)) (branch if (integer 2) then (block)) else (block)))
        ---
        "
    ]]
    .assert_eq(&dump("if 1 {} else if false {} else if 2 {} else {}"));
}

#[test]
fn while_loop() {
    expect![[r#"
        (ast while (bool true) (block))
        ---
    "#]]
    .assert_eq(&dump("while true {}"));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token] @ 10..10: expected `{`, found the end of the file
    "#]]
    .assert_eq(&dump("while true"));

    expect![[r#"
        (ast)
        ---
        error[unexpected_token] @ 5..5: expected expression, found the end of the file
    "#]]
    .assert_eq(&dump("while"));
}

#[test]
fn function_decl() {
    expect![["
        (ast (func void (block)))
        ---
    "]]
    .assert_eq(&dump("func void() {}"));

    expect![["
        (ast)
        ---
        error[unexpected_token] @ 5..9: expected an identifier, found a type
    "]]
    .assert_eq(&dump("func Void() {}"));

    expect![["
        (ast (func add (a Number) (b Number) Number (block)))
        ---
    "]]
    .assert_eq(&dump("func add(a Number, b Number) Number {}"));

    expect![["
        (ast)
        ---
        error[unexpected_token] @ 11..17: expected a type, found an identifier
    "]]
    .assert_eq(&dump("func add(a number, b Number) Number {}"));

    expect![["
        (ast (func f (block)) (var y Int) (var z Int))
        ---
        error[unexpected_token] @ 17..18: expected a type, found `}`
    "]]
    .assert_eq(&dump("func f() { var x } var y Int var z Int"));
}

#[test]
fn var_decl() {
    expect![["
        (ast (var i Number))
        ---
    "]]
    .assert_eq(&dump("var i Number"));

    expect![["
        (ast (var i Number = (integer 0)))
        ---
    "]]
    .assert_eq(&dump("var i Number = 0"));

    expect![["
        (ast (var i Number = (if (branch if (integer 1) then (block (integer 1))) else (block (integer 0)))))
        ---
    "]]
    .assert_eq(&dump("var i Number = if 1 { 1 } else { 0 }"));
}

#[test]
fn return_stmt() {
    expect![["
        (ast (block (return)))
        ---
    "]]
    .assert_eq(&dump("{ return }"));

    expect![["
        (ast (block (empty) (empty) (empty) (empty) (return (integer 0))))
        ---
    "]]
    .assert_eq(&dump("{;;;;return 0;;;;;;;;}"));

    expect![[r#"
        (ast (block (return (call (ident call) ()))))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        {
            return
                call()
        }
    "}));

    expect![["
        (ast (block))
        ---
        error[unexpected_token] @ 9..10: expected expression, found `+`
    "]]
    .assert_eq(&dump("{ return + }"));

    expect![["
        (ast (block))
        ---
        error[invalid_token] @ 9..10: invalid token
        error[unexpected_token] @ 9..10: expected expression, found an invalid token
    "]]
    .assert_eq(&dump("{ return $ }"));
}

#[test]
fn assignment() {
    expect![["
        (ast (assign (ident i) = (integer 0)))
        ---
    "]]
    .assert_eq(&dump("i = 0"));
}

#[test]
fn logical() {
    expect![["
        (ast (and (bool true) (bool true) (bool false)))
        ---
    "]]
    .assert_eq(&dump("true and true and false"));

    expect![["
        (ast (or (bool true) (bool false) (bool true)))
        ---
    "]]
    .assert_eq(&dump("true or false or true"));

    expect![["
        (ast)
        ---
        error[cannot_mix_and_or] @ 14..17: `and` and `or` cannot be mixed; use parenthesis
    "]]
    .assert_eq(&dump("true or false and true"));
}

#[test]
fn not() {
    expect![[r#"
        (ast (not (bool false)))
        ---
    "#]]
    .assert_eq(&dump("not false"));

    expect![[r#"
        (ast (and (not (bool true)) (bool false)))
        ---
    "#]]
    .assert_eq(&dump("not true and false"));
}

#[test]
fn precedence() {
    expect![[
        "
        (ast (assign (ident i) = (!= (>= (== (> (- (+ (integer 3) (% (* (integer 4) (integer 5)) (integer 6))) (/ (/ (integer 8) (integer 2)) (integer 2))) (- (- (integer 10) (integer 4)) (integer 3))) (integer 7)) (* (integer 2) (integer 3))) (integer 5))))
        ---
        "
    ]]
    .assert_eq(&dump(
        "i = 3 + 4 * 5 % 6 - 8 / 2 / 2 > 10 - 4 - 3 == 7 >= 2 * 3 != 5",
    ));
}

#[test]
fn neg() {
    expect![["
        (ast (neg (integer 1)))
        ---
    "]]
    .assert_eq(&dump("-1"));

    expect![["
        (ast)
        ---
        error[unexpected_token] @ 1..2: expected expression, found `-`
    "]]
    .assert_eq(&dump("--1"));
}

#[test]
fn power() {
    expect![["
        (ast (** (integer 2) (integer 3)))
        ---
    "]]
    .assert_eq(&dump("2 ** 3"));

    expect![["
        (ast (** (integer 2) (integer 3) (integer 4)))
        ---
    "]]
    .assert_eq(&dump("2 **3** 4"));

    expect![["
        (ast (neg (integer 2)))
        ---
        error[unexpected_token] @ 3..5: expected expression, found `**`
    "]]
    .assert_eq(&dump("-2 ** 3"));

    expect![["
        (ast (** (neg (integer 2)) (integer 3)))
        ---
    "]]
    .assert_eq(&dump("(-2) ** 3"));

    expect![["
        (ast)
        ---
        error[unexpected_token] @ 5..6: expected expression, found `-`
    "]]
    .assert_eq(&dump("2 ** -3"));

    expect![["
        (ast (** (integer 2) (neg (integer 3))))
        ---
    "]]
    .assert_eq(&dump("2 ** (-3)"));
}

#[test]
fn call() {
    expect![["
        (ast (call (ident void) ()))
        ---
    "]]
    .assert_eq(&dump("void()"));

    expect![["
        (ast (call (ident add) ((integer 1), (integer 2))))
        ---
    "]]
    .assert_eq(&dump("add(1, 2)"));

    expect![[r#"
        (ast (call (ident curry) ((string "test")) ((integer 2))))
        ---
    "#]]
    .assert_eq(&dump(r#"(curry)("test")(2)"#));

    expect![[r#"
        (ast (call (ident a) ((ident b))))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        a
        (b)
    "}));

    expect![[r#"
        (ast (assign (ident x) = (call (integer 1) ((integer 2)))))
        ---
    "#]]
    .assert_eq(&dump(indoc! {"
        x = 1
        (2)
    "}));
}
