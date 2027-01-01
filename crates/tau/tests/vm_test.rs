use assert2::check;
use indoc::indoc;
use tau::{
    native::Natives,
    natives,
    vm::{Heap, Panic},
};
use tau_macros::native;

use crate::common::run;

mod common;

#[native]
fn assert(condition: bool) {
    check!(condition);
}

#[native]
fn assert_int_eq(a: i64, b: i64) {
    check!(a == b);
}

#[native]
fn assert_int_ne(a: i64, b: i64) {
    check!(a != b);
}

#[native]
fn assert_bool_eq(a: bool, b: bool) {
    check!(a == b);
}

#[native]
fn assert_bool_ne(a: bool, b: bool) {
    check!(a != b);
}

#[native]
fn assert_str_eq(a: &str, b: &str) {
    check!(a == b);
}

#[native]
fn assert_str_ne(a: &str, b: &str) {
    check!(a != b);
}

#[native]
const fn ret_int() -> i64 {
    18
}

#[native]
const fn ret_bool() -> bool {
    true
}

const NATIVES: Natives<Heap> = natives![Heap:
    assert,
    assert_int_eq,
    assert_int_ne,
    assert_bool_eq,
    assert_bool_ne,
    assert_str_eq,
    assert_str_ne,
    ret_int,
    ret_bool,
];

fn check_panic<'src>(text: impl Into<&'src str>, expected: Panic) {
    let result = run(text, NATIVES);

    check!(result == Some(expected));
}

fn check_no_panic<'src>(text: impl Into<&'src str>) {
    let result = run(text, NATIVES);

    check!(result == None);
}

#[test]
fn max_frames() {
    check_panic("func f() { f() }; f()", Panic::MaxFramesExceeded);
}

#[test]
fn max_steps() {
    check_panic("while true {}", Panic::MaxStepsExceeded);
}

#[test]
fn constants() {
    check_no_panic(r#"assert_int_eq(10, 10)"#);
    check_no_panic(r#"assert_int_ne(8, 7)"#);

    check_no_panic(r#"assert_int_eq(0x4f6f88, 0x4f6f88)"#);
    check_no_panic(r#"assert_int_ne(0x21ea3e, 0x138407)"#);

    check_no_panic(r#"assert_bool_eq(true, true)"#);
    check_no_panic(r#"assert_bool_ne(true, false)"#);

    check_no_panic(r#"assert_str_eq("test", "test")"#);
    check_no_panic(r#"assert_str_ne("first", "second")"#);
}

#[test]
fn addition() {
    check_no_panic(r#"assert_int_eq(5 + 5, 10)"#);
    check_panic(r#"0x7FFFFFFFFFFFFFFF + 1"#, Panic::Overflow);
}

#[test]
fn subtraction() {
    check_no_panic(r#"assert_int_eq(10 - 3, 7)"#);
    check_panic(r#"-0x7FFFFFFFFFFFFFFF - 2"#, Panic::Overflow);
}

#[test]
fn multiplication() {
    check_no_panic(r#"assert_int_eq(3 * 12, 36)"#);
    check_panic(r#"0x100000000 * 0x100000001"#, Panic::Overflow);
}

#[test]
fn division() {
    check_no_panic(r#"assert_int_eq(16 / 4, 4)"#);
    check_panic(r#"(-0x7FFFFFFFFFFFFFFF - 1) / -1"#, Panic::Overflow);
    check_panic(r#"2 / 0"#, Panic::ZeroDivisor);
}

#[test]
fn modulo() {
    check_no_panic(r#"assert_int_eq(15 % 4, 3)"#);
    check_panic(r#"(-0x7FFFFFFFFFFFFFFF - 1) % -1"#, Panic::Overflow);
    check_panic(r#"2 % 0"#, Panic::ZeroDivisor);
}

#[test]
fn exponentiation() {
    check_no_panic(r#"assert_int_eq(3 ** 4, 81)"#);
    check_panic(r#"10000000 ** 1000000000"#, Panic::Overflow);
    check_panic(r#"2 ** (-1)"#, Panic::NegativeExponent);
}

#[test]
fn negation() {
    check_no_panic(r#"assert_int_eq((1 * -1), -1)"#);
    check_panic(r#"-(-0x7FFFFFFFFFFFFFFF - 1)"#, Panic::Overflow);
}

#[test]
fn concatenation() {
    check_no_panic(r#"assert_str_eq("hello" + " " + "world", "hello world")"#);
}

#[test]
fn comparison() {
    check_no_panic(r#"assert(1 == 1)"#);
    check_no_panic(r#"assert(1 != 2)"#);

    check_no_panic(r#"assert(2 < 3)"#);
    check_no_panic(r#"assert(5 > 4)"#);

    check_no_panic(r#"assert(2 <= 3)"#);
    check_no_panic(r#"assert(3 <= 3)"#);
    check_no_panic(r#"assert(5 >= 4)"#);
    check_no_panic(r#"assert(5 >= 5)"#);

    check_no_panic(r#"assert(2 < 3 < 4)"#);
    check_no_panic(r#"assert(8 < 11 == 11)"#);
    check_no_panic(r#"assert(not 4 > 6 and 5 == 5)"#);
    check_no_panic(r#"assert(4 > 6 or 9 == 9 or 5 == 8)"#);

    check_no_panic(r#"assert(true == true)"#);
    check_no_panic(r#"assert(true != false)"#);

    check_no_panic(r#"assert("test" == "test")"#);
    check_no_panic(r#"assert("test" != "test2")"#);
}

#[test]
fn not() {
    check_no_panic(r#"assert_bool_ne(true, not true)"#);
}

#[test]
fn globals() {
    check_no_panic(indoc! {"
        var i Int = 3
        assert_int_eq(i, 3)
    "});
    check_no_panic(indoc! {"
        var i Int = 0
        i = 2
        assert_int_eq(i, 2)
    "});
}

#[test]
fn jumps() {
    check_no_panic(indoc! {"
        var i Int = 0

        while i < 10 {
            if i == 10 {
                assert(false)
            }

            i = i + 1
        }

        assert_int_eq(i, 10)
    "});
}

#[test]
fn returns() {
    check_no_panic(indoc! {"
        func f() { 5 }
        f()
    "});

    check_no_panic(indoc! {"
        func f() Int { 5 }
        assert_int_eq(f(), 5)
    "});

    check_no_panic("assert_int_eq(ret_int(), 18)");
    check_no_panic("assert_bool_eq(ret_bool(), true)");
}
