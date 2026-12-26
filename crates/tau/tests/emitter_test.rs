mod common;

use expect_test::expect;
use indoc::indoc;
use tau::ast::Dump;

use crate::common::emit;

fn dump<'src>(text: impl Into<&'src str>) -> String {
    let (program, pool) = emit(text);

    format!("{}", Dump::new(&program, &pool),)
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
        		r1 Int
        		r2 Int
        		r3 Fn#f0
        		r4 Int
        		r5 Int
        		r6 Int
        	0: r0 = load_func f0
        	1: r3 = load_func f0
        	2: r6 = load_int 0
        	3: r4 = copy r6
        	4: r6 = load_int 1
        	5: r5 = copy r6
        	6: r6 = call r3(r4,r5,)
        	7: r1 = copy r6
        	8: r3 = load_func f0
        	9: r6 = load_int 0
        	10: r5 = copy r6
        	11: r6 = load_int 2
        	12: r4 = copy r6
        	13: r6 = call r3(r4,r5,)
        	14: r2 = copy r6
        	15: r6 = call r0(r1,r2,)
        	16: return_unit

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
        	3: r2 = get_global g0
        	4: r2 = copy r0
        	5: store_global g0, r2
        	6: return_unit

        func f1 run() Unit
        	regs:
        		r0 Fn#f0
        		r1 Unit
        	0: r0 = load_func f0
        	1: r1 = call r0()
        	2: return_unit

        func f2 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Int
        		r2 Fn#f1
        		r3 Unit
        	0: r0 = load_int 0
        	1: r1 = get_global g0
        	2: r1 = copy r0
        	3: store_global g0, r1
        	4: r2 = load_func f1
        	5: r3 = call r2()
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
        	1: r1 = get_global g0
        	2: r1 = copy r0
        	3: store_global g0, r1
        	4: r0 = load_int 0
        	5: return r0
        	6: r0 = get_global g0
        	7: r0 = copy r2
        	8: store_global g0, r0
        	9: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 0
        i = { return 0 }
    "}));

    expect![[r#"
        func f0 f(r0 Int,) Unit
        	regs:
        	0: return_unit

        func f1 $entrypoint() Unit
        	regs:
        		r0 Fn#f0
        		r1 Int
        		r2 Int
        		r3 Unit
        	0: r0 = load_func f0
        	1: r2 = load_int 0
        	2: return r2
        	3: r1 = copy r3
        	4: r3 = call r0(r1,)
        	5: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func f(i Int) {
            i
        }

        f({ return 0 })
    "}));
}

#[test]
fn associativity() {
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
        	0: r0 = load_int 1
        	1: r1 = get_global g0
        	2: r1 = copy r0
        	3: store_global g0, r1
        	4: r2 = get_global g0
        	5: r3 = load_int 5
        	6: r4 = get_global g0
        	7: r4 = copy r3
        	8: store_global g0, r4
        	9: r3 = get_global g0
        	10: r0 = add.int r2, r3
        	11: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        var i Int = 1

        i + ({ i = 5; i })
    "}));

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

        func f2 $entrypoint() Unit
        	regs:
        		r0 Int
        		r1 Fn#f0
        		r2 Int
        		r3 Fn#f1
        		r4 Int
        	0: r1 = load_func f0
        	1: r2 = call r1()
        	2: r3 = load_func f1
        	3: r4 = call r3()
        	4: r0 = pow.int r2, r4
        	5: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        func a() Int { 1 }
        func b() Int { 2 }

        a() ** b()
    "}));
}

#[test]
fn comparison() {
    expect![[r#"
        func f0 $entrypoint() Unit
        	regs:
        		r0 Bool
        		r1 Int
        		r2 Int
        	0: r1 = load_int 1
        	1: r2 = load_int 2
        	2: r0 = lt.int r1, r2
        	3: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 < 2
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
        	3: return_unit

    "#]]
    .assert_eq(&dump(indoc! {"
        1 > 2
    "}));
}
