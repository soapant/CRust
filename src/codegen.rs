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
        Expr::Binary { op, lhs, rhs } => {
            let mut s = gen_expr(lhs);
            s.push_str("    push %rax\n");
            s.push_str(&gen_expr(rhs));
            s.push_str("    pop %rcx\n");
            match op {
                crate::parser::BinOp::Add => s.push_str("    add %rcx, %rax\n"),
                crate::parser::BinOp::Sub => { s.push_str("    sub %rcx, %rax\n"); }
                crate::parser::BinOp::Mul => s.push_str("    imul %rcx, %rax\n"),
                crate::parser::BinOp::Div => {
                    s.push_str("    mov %rax, %rdx\n");
                }
            }
            s
        }
    }
}
