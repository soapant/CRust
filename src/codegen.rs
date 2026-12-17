use crate::parser::{Program, Function, Stmt, Expr};

pub fn generate(program: &Program) -> String {
    let mut out = String::new();
    for func in &program.functions {
        out.push_str(&gen_function(func));
    }
    out
}

fn gen_function(func: &Function) -> String {
    let mut s = String::new();
    s.push_str(&format!(".globl {}\n", func.name));
    s.push_str(&format!("{}:\n", func.name));
    for stmt in &func.body {
        s.push_str(&gen_stmt(stmt));
    }
    s
}

fn gen_stmt(stmt: &Stmt) -> String {
    match stmt {
        Stmt::Return(expr) => {
            let mut s = gen_expr(expr);
            s.push_str("    ret\n");
            s
        }
    }
}

fn gen_expr(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => format!("    mov ${}, %rax\n", n),
    }
}
