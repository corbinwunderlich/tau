#![allow(clippy::too_many_lines)]

mod common;

use expect_test::expect;
use indoc::indoc;
use tau::ast::Dump;

use crate::common::emit;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (program, pool) = emit(text);

    format!("{}", Dump::new(&program, &pool))
}

#[test]
fn var_decl() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Bool
        		r2 Unit
        	0: r1 = load_bool false
        	1: r0 = copy r1
        	2: r1 = load_bool true
        	3: r0 = copy r1
        	4: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        {
            var i Bool = false
            i = true
        }
    "}));
}

#[test]
fn branching() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Unit
        		r3 Bool
        		r4 Int
        		r5 Int
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: r3 = load_bool true
        	4: jump_if_false r3, @9
        	5: r0 = load_int 1
        	6: r4 = copy r0
        	7: store_global g0, r4
        	8: jump @12
        	9: r0 = load_int 2
        	10: r5 = copy r0
        	11: store_global g0, r5
        	12: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0

        if true { i = 1 } else { i = 2 }
    "}));

    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Unit
        		r1 Bool
        		r2 Int
        	0: r1 = load_bool true
        	1: jump_if_false r1, @4
        	2: return_unit
        	3: jump @5
        	4: return_unit
        	5: r2 = copy r0
        	6: store_global g0, r2
        	7: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = if true { return } else { return }
    "}));
}

#[test]
fn loops() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Bool
        		r3 Int
        		r4 Int
        		r5 Unit
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: r0 = get_global g0
        	4: r3 = load_int 10
        	5: r2 = lt.int r0, r3
        	6: jump_if_false r2, @13
        	7: r0 = get_global g0
        	8: r4 = load_int 1
        	9: r3 = add.int r0, r4
        	10: r4 = copy r3
        	11: store_global g0, r4
        	12: jump @3
        	13: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0

        while i < 10 {
            i = i + 1
        }
    "}));
}

#[test]
fn blocks() {
    expect![[r#"
        func f0 f(r0 Int,) Int
        	regs:
        		r1 Int
        		r2 Int
        	0: r2 = load_int 1
        	1: r1 = sub.int r0, r2
        	2: return r1

        func f1 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        		r3 Int
        		r4 Fn#f0
        		r5 Fn#f0
        		r6 Int
        		r7 Int
        		r8 Fn#f0
        		r9 Int
        	0: r3 = load_int 0
        	1: r0 = copy r3
        	2: r4 = load_func f0
        	3: r5 = copy r4
        	4: r7 = load_int 1
        	5: r3 = add.int r0, r7
        	6: r6 = copy r3
        	7: r3 = call r5(r6,)
        	8: r3 = load_int 1
        	9: r1 = copy r3
        	10: r4 = load_func f0
        	11: r8 = copy r4
        	12: r7 = load_int 1
        	13: r6 = add.int r1, r7
        	14: r9 = copy r6
        	15: r6 = call r8(r9,)
        	16: r2 = copy r6
        	17: r9 = load_int 1
        	18: r7 = load_int 1
        	19: r6 = add.int r9, r7
        	20: r7 = load_int 1
        	21: r6 = add.int r6, r7
        	22: r7 = load_int 1
        	23: r6 = add.int r6, r7
        	24: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func f(i Int) Int {
            i - 1
        }

        {
            var i Int = {
                var a Int = 0
                f(a + 1)

                var b Int = 1
                f(b + 1)
            }

            1 + 1 + 1 + 1
        }
    "}));
}

#[test]
fn logical() {
    expect![[r#"
        globals:
        	 g0: Bool
        	 g1: Bool
        	 g2: Bool

        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Bool
        		r2 Bool
        		r3 Bool
        		r4 Bool
        	0: r0 = load_bool true
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: r0 = load_bool false
        	4: r2 = copy r0
        	5: store_global g1, r2
        	6: r0 = load_bool true
        	7: r3 = copy r0
        	8: store_global g2, r3
        	9: r4 = get_global g0
        	10: r0 = copy r4
        	11: jump_if_false r0, @17
        	12: r4 = get_global g1
        	13: r0 = copy r4
        	14: jump_if_false r0, @17
        	15: r4 = get_global g2
        	16: r0 = copy r4
        	17: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var a Bool = true
        var b Bool = false
        var c Bool = true

        a and b and c
    "}));

    expect![[r#"
        globals:
        	 g0: Bool
        	 g1: Bool
        	 g2: Bool

        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Bool
        		r2 Bool
        		r3 Bool
        		r4 Bool
        	0: r0 = load_bool true
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: r0 = load_bool false
        	4: r2 = copy r0
        	5: store_global g1, r2
        	6: r0 = load_bool true
        	7: r3 = copy r0
        	8: store_global g2, r3
        	9: r4 = get_global g0
        	10: r0 = copy r4
        	11: jump_if_true r0, @17
        	12: r4 = get_global g1
        	13: r0 = copy r4
        	14: jump_if_true r0, @17
        	15: r4 = get_global g2
        	16: r0 = copy r4
        	17: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var a Bool = true
        var b Bool = false
        var c Bool = true

        a or b or c
    "}));
}

#[test]
fn unary() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        	0: r0 = load_int 1
        	1: r1 = neg.int r0
        	2: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        -1
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Bool
        	0: r0 = load_bool true
        	1: r1 = not.bool r0
        	2: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        not true
    "}));
}

#[test]
fn comparison() {
    expect![[r#"
        consts:
        	c0 = Str "a"
        	c1 = Str "b"

        globals:
        	 g0: Str
        	 g1: Str
        	 g2: Bool

        func f0 $entrypoint() Unit
        	regs:
        		r0 Str
        		r1 Str
        		r2 Str
        		r3 Bool
        		r4 Str
        		r5 Bool
        	0: r0 = load_const c0
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: r0 = load_const c1
        	4: r2 = copy r0
        	5: store_global g1, r2
        	6: r0 = get_global g0
        	7: r4 = get_global g1
        	8: r3 = eq.str r0, r4
        	9: r3 = not.bool r3
        	10: r5 = copy r3
        	11: store_global g2, r5
        	12: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        var a Str = "a"
        var b Str = "b"
        var c Bool = a != b
    "#}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Int
        		r2 Int
        	0: r1 = load_int 1
        	1: r2 = load_int 2
        	2: r0 = lt.int r1, r2
        	3: jump_if_false r0, @6
        	4: r1 = load_int 3
        	5: r0 = lt.int r2, r1
        	6: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 < 2 < 3
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Int
        		r2 Int
        	0: r1 = load_int 1
        	1: r2 = load_int 2
        	2: r0 = lt.int r2, r1
        	3: jump_if_false r0, @6
        	4: r1 = load_int 2
        	5: r0 = le.int r1, r2
        	6: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 > 2 >= 2
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Int
        		r2 Int
        	0: r1 = load_int 1
        	1: r2 = load_int 1
        	2: r0 = eq.int r1, r2
        	3: jump_if_false r0, @6
        	4: r1 = load_int 2
        	5: r0 = le.int r2, r1
        	6: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 == 1 <= 2
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Int
        		r2 Int
        	0: r1 = load_int 1
        	1: r2 = load_int 1
        	2: r0 = eq.int r1, r2
        	3: jump_if_false r0, @6
        	4: r1 = load_int 2
        	5: r0 = le.int r2, r1
        	6: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 == 1 <= 2
    "}));

    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Bool
        		r2 Bool
        	0: r1 = load_bool true
        	1: r2 = load_bool true
        	2: r0 = eq.bool r1, r2
        	3: jump_if_false r0, @7
        	4: r1 = load_bool false
        	5: r0 = eq.bool r2, r1
        	6: r0 = not.bool r0
        	7: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        true == true != false
    "}));
}

#[test]
fn concatenation() {
    expect![[r#"
        consts:
        	c0 = Str "first"
        	c1 = Str "second"

        func f0 $entrypoint() Unit
        	regs:
        		r0 Str
        		r1 Str
        		r2 Str
        	0: r1 = load_const c0
        	1: r2 = load_const c1
        	2: r0 = concat.str r1, r2
        	3: r2 = load_const c0
        	4: r0 = concat.str r0, r2
        	5: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        "first" + "second" + "first"
    "#}));
}

#[test]
fn product() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        	0: r1 = load_int 1
        	1: r2 = load_int 2
        	2: r0 = mul.int r1, r2
        	3: r2 = load_int 2
        	4: r0 = div.int r0, r2
        	5: r2 = load_int 1
        	6: r0 = mod.int r0, r2
        	7: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        1 * 2 / 2 % 1
    "#}));
}

#[test]
fn exponentiation() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        		r3 Int
        		r4 Int
        	0: r1 = load_int 2
        	1: r2 = load_int 3
        	2: r3 = load_int 4
        	3: r4 = load_int 5
        	4: r0 = pow.int r3, r4
        	5: r0 = pow.int r2, r0
        	6: r0 = pow.int r1, r0
        	7: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        2 ** 3 ** 4 ** 5
    "#}));

    expect![[r#"
        func f0 a() Int
        	regs:
        		r0 Int
        	0: r0 = load_int 1
        	1: return r0

        func f1 b() Int
        	regs:
        		r0 Int
        	0: r0 = load_int 2
        	1: return r0

        func f2 c() Int
        	regs:
        		r0 Int
        	0: r0 = load_int 3
        	1: return r0

        func f3 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Fn#f0
        		r2 Fn#f0
        		r3 Int
        		r4 Fn#f1
        		r5 Fn#f1
        		r6 Int
        		r7 Fn#f2
        		r8 Fn#f2
        		r9 Int
        	0: r1 = load_func f0
        	1: r2 = copy r1
        	2: r3 = call r2()
        	3: r4 = load_func f1
        	4: r5 = copy r4
        	5: r6 = call r5()
        	6: r7 = load_func f2
        	7: r8 = copy r7
        	8: r9 = call r8()
        	9: r0 = pow.int r6, r9
        	10: r0 = pow.int r3, r0
        	11: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func a() Int { 1 }
        func b() Int { 2 }
        func c() Int { 3 }

        a() ** b() ** c()
    "}));

    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        		r3 Int
        		r4 Int
        	0: r2 = load_int 2
        	1: r3 = load_int 1
        	2: r4 = load_int 2
        	3: r1 = pow.int r3, r4
        	4: r1 = pow.int r2, r1
        	5: r3 = load_int 3
        	6: r4 = load_int 4
        	7: r2 = add.int r3, r4
        	8: r0 = add.int r1, r2
        	9: r2 = copy r0
        	10: store_global g0, r2
        	11: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = (2 ** 1 ** 2) + (3 + 4)
    "}));
}

#[test]
fn const_int() {
    expect![[r#"
        consts:
        	c0 = Int 32768

        globals:
        	 g0: Int
        	 g1: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        	0: r0 = load_int 1
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: r0 = load_const c0
        	4: r2 = copy r0
        	5: store_global g1, r2
        	6: return_unit

    "#]]
    .assert_eq(&dump(indoc! {r#"
        var a Int = 1
        var b Int = 0x8000
    "#}));
}

#[test]
fn basic() {
    expect![[r#"
        func f0 min(r0 Int,r1 Int,) Int
        	regs:
        		r2 Int
        		r3 Bool
        	0: r3 = lt.int r0, r1
        	1: jump_if_false r3, @4
        	2: r2 = copy r0
        	3: jump @5
        	4: r2 = copy r1
        	5: return r2

        func f1 $entrypoint() Unit
        	regs:
        		r0 Fn#f0
        		r1 Fn#f0
        		r2 Int
        		r3 Int
        		r4 Fn#f0
        		r5 Int
        		r6 Int
        		r7 Int
        		r8 Fn#f0
        		r9 Int
        		r10 Int
        	0: r0 = load_func f0
        	1: r1 = copy r0
        	2: r0 = load_func f0
        	3: r4 = copy r0
        	4: r7 = load_int 0
        	5: r5 = copy r7
        	6: r7 = load_int 1
        	7: r6 = copy r7
        	8: r7 = call r4(r5,r6,)
        	9: r2 = copy r7
        	10: r0 = load_func f0
        	11: r8 = copy r0
        	12: r6 = load_int 0
        	13: r9 = copy r6
        	14: r6 = load_int 2
        	15: r10 = copy r6
        	16: r6 = call r8(r9,r10,)
        	17: r3 = copy r6
        	18: r6 = call r1(r2,r3,)
        	19: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func min(a Int, b Int) Int {
            if a < b { a } else { b }
        }

        min(min(0, 1), min(0, 2))
    "}));
}

#[test]
fn unit() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 inc() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        	0: r1 = get_global g0
        	1: r2 = load_int 1
        	2: r0 = add.int r1, r2
        	3: r2 = copy r0
        	4: store_global g0, r2
        	5: return_unit

        func f1 run() Unit
        	regs:
        		r0 Fn#f0
        		r1 Fn#f0
        		r2 Unit
        	0: r0 = load_func f0
        	1: r1 = copy r0
        	2: r2 = call r1()
        	3: return_unit

        func f2 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Fn#f1
        		r3 Fn#f1
        		r4 Unit
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: r2 = load_func f1
        	4: r3 = copy r2
        	5: r4 = call r3()
        	6: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0

        func inc() {
            i = i + 1
        }

        func run() {
            return inc()
        }

        run()
    "}));

    expect![[r#"
        func f0 a() Int
        	regs:
        		r0 Int
        	0: r0 = load_int 1
        	1: return r0

        func f1 f() Unit
        	regs:
        		r0 Fn#f0
        		r1 Fn#f0
        		r2 Int
        	0: r0 = load_func f0
        	1: r1 = copy r0
        	2: r2 = call r1()
        	3: return_unit

        func f2 $entrypoint() Unit
        	regs:
        	0: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func a() Int { 1 }
        func f() { a() }
    "}));
}

#[test]
fn never() {
    expect![[r#"
        globals:
        	 g0: Int

        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Unit
        	0: r0 = load_int 0
        	1: r1 = copy r0
        	2: store_global g0, r1
        	3: return_unit
        	4: r0 = copy r2
        	5: store_global g0, r0
        	6: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0
        i = { return }
    "}));
}

#[test]
fn associativity() {
    // known issue: this should be 6, but this will never be solved because it will require
    // intricate lookahead that will severely hurt performance and maintainability
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Int
        	0: r1 = load_int 1
        	1: r0 = copy r1
        	2: r2 = load_int 5
        	3: r0 = copy r2
        	4: r1 = add.int r0, r0
        	5: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        {
            var i Int = 1

            i + ({ i = 5; i })
        }
    "}));
}
