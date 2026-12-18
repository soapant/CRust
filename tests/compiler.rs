use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn compile_and_run(label: &str, src: &str) -> i32 {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "crust-test-{}-{}-{}",
        std::process::id(),
        label,
        n
    ));
    fs::create_dir_all(&dir).expect("create temp test dir");
    fs::write(dir.join("main.c"), src).expect("write test main.c");

    let compiled = Command::new(env!("CARGO_BIN_EXE_crust"))
        .arg("main.c")
        .current_dir(&dir)
        .output()
        .expect("run crust binary");
    assert!(
        compiled.status.success(),
        "compiler failed for {label}:\n{src}\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&compiled.stdout),
        String::from_utf8_lossy(&compiled.stderr),
    );

    let ran = Command::new(dir.join("out"))
        .output()
        .expect("run compiled program");
    let code = ran
        .status
        .code()
        .unwrap_or_else(|| panic!("compiled program killed by signal for {label}:\n{src}"));

    let _ = fs::remove_dir_all(&dir);
    code
}

fn check(label: &str, src: &str, expected: i32) {
    assert_eq!(
        compile_and_run(label, src),
        expected,
        "wrong exit code for {label}:\n{src}"
    );
}

#[test]
fn arithmetic() {
    check("literal", "int main() { return 42; }", 42);
    check("add", "int main() { return 1 + 2; }", 3);
    check("precedence", "int main() { return 1 + 2 * 3; }", 7);
    check("parens", "int main() { return (1 + 2) * 3; }", 9);
    check("sub", "int main() { return 20 - 8; }", 12);
    check("div", "int main() { return 20 / 4; }", 5);
    check("mod", "int main() { return 17 % 5; }", 2);
}

#[test]
fn unary_minus() {
    check("neg_literal", "int main() { return -5; }", 251);
    check("neg_paren", "int main() { return -(2 + 3); }", 251);
    check("neg_var", "int main() { int x = 5; return -x; }", 251);
    check("double_neg", "int main() { return - -5; }", 5);
    check("binary_minus_unary", "int main() { return 10 - -3; }", 13);
    check("neg_binds_tighter", "int main() { return -2 + 10; }", 8);
}

#[test]
fn variables_and_assignment() {
    check("decl", "int main() { int x = 10; return x; }", 10);
    check(
        "reassign",
        "int main() { int x = 10; x = 33; return x; }",
        33,
    );
    check(
        "two_vars",
        "int main() { int x = 3; int y = 4; return x * y; }",
        12,
    );
}

#[test]
fn compound_assignment() {
    check("plus_eq", "int main() { int x = 10; x += 5; return x; }", 15);
    check("minus_eq", "int main() { int x = 10; x -= 3; return x; }", 7);
    check("star_eq", "int main() { int x = 6; x *= 7; return x; }", 42);
    check("slash_eq", "int main() { int x = 20; x /= 4; return x; }", 5);
    check(
        "percent_eq",
        "int main() { int x = 17; x %= 5; return x; }",
        2,
    );
    check(
        "no_spaces",
        "int main() { int x = 6; x*=7; return x; }",
        42,
    );
    check(
        "chained",
        "int main() { int x = 1; x += 2; x *= 10; x -= 5; return x; }",
        25,
    );
}

#[test]
fn compound_assignment_rhs() {
    check(
        "rhs_precedence",
        "int main() { int x = 2; x *= 3 + 4; return x; }",
        14,
    );
    check(
        "self_rhs",
        "int main() { int x = 3; x += x * 2; return x; }",
        9,
    );
    check(
        "unary_rhs",
        "int main() { int x = 10; x += -4; return x; }",
        6,
    );
}

#[test]
fn if_statement() {
    check("if_true", "int main() { if (1) return 42; return 0; }", 42);
    check("if_false", "int main() { if (0) return 42; return 7; }", 7);
    check(
        "if_negative_is_true",
        "int main() { if (-1) return 42; return 0; }",
        42,
    );
    check(
        "if_compare",
        "int main() { int x = 10; if (x == 10) return 42; return 0; }",
        42,
    );
}

#[test]
fn comparisons() {
    check("lt", "int main() { return 3 < 5; }", 1);
    check("gt", "int main() { return 3 > 5; }", 0);
    check("le", "int main() { return 5 <= 5; }", 1);
    check("ge", "int main() { return 5 >= 6; }", 0);
    check("eq", "int main() { return 5 == 5; }", 1);
    check("neq", "int main() { return 5 != 5; }", 0);
}

#[test]
fn while_loops() {
    check(
        "sum_to_five",
        "int main() { int x = 0; int i = 0; \
         while (i < 5) { x += i; i += 1; } return x; }",
        10,
    );
    check(
        "factorial",
        "int main() { int n = 5; int result = 1; \
         while (n > 0) { result *= n; n -= 1; } return result; }",
        120,
    );
    check(
        "never_entered",
        "int main() { int x = 1; while (x > 5) { x += 1; } return x; }",
        1,
    );
}

#[test]
fn division_and_modulo_signs() {
    check("div_trunc", "int main() { return -7 / 2; }", 253); 
    check("mod_sign", "int main() { return -17 % 5; }", 254); 
    check(
        "compound_mod_sign",
        "int main() { int x = -17; x %= 5; return x; }",
        254,
    );
}

#[test]
fn functions() {
    check(
        "one_param",
        "int foo(int x) { return x + 1; } \
         int main() { int x = 1; return foo(x); }",
        2,
    );
    check(
        "two_params",
        "int add(int a, int b) { return a + b; } \
         int main() { return add(20, 22); }",
        42,
    );
    check(
        "zero_params",
        "int seven() { return 7; } int main() { return seven(); }",
        7,
    );
    check(
        "expr_args",
        "int add(int a, int b) { return a + b; } \
         int main() { return add(20 + 1, 21); }",
        42,
    );
    check(
        "param_and_local",
        "int add(int a, int b) { int s = a + b; return s; } \
         int main() { return add(20, 22); }",
        42,
    );
    check(
        "call_in_expr",
        "int foo(int x) { return x + 1; } \
         int main() { return foo(1) + 40; }",
        42,
    );
    check(
        "nested_call_later_arg",
        "int add(int a, int b) { return a + b; } \
         int inc(int x) { return x + 1; } \
         int main() { return add(40, inc(1)); }",
        42,
    );
    check(
        "nested_call_first_arg",
        "int add(int a, int b) { return a + b; } \
         int inc(int x) { return x + 1; } \
         int main() { return add(inc(41), 0); }",
        42,
    );
    check(
        "call_statement",
        "int foo(int x) { return x + 1; } \
         int main() { foo(1); return 7; }",
        7,
    );
    check(
        "same_param_name",
        "int foo(int x) { return x + 1; } \
         int bar(int x) { return x * 2; } \
         int main() { return foo(1) + bar(10); }",
        22,
    );
}

#[test]
fn recursive_functions() {
    check(
        "factorial",
        "int fact(int n) { if (n <= 1) return 1; \
         return n * fact(n - 1); } \
         int main() { return fact(5); }",
        120,
    );
}
