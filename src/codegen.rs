use crate::parser::{Program, Function, Stmt, Expr};
use std::collections::HashMap;

pub struct Codegen {
    next_offset: usize,            
    vars: std::collections::HashMap<String, usize>,
}

impl Codegen {
    pub fn new() -> Self {
        Codegen { next_offset: 0, vars: HashMap::new() }
    }

    fn alloc_var(&mut self, name: &str) -> usize {
        self.next_offset += 4;
        self.vars.insert(name.to_string(), self.next_offset);
        self.next_offset
    }

    pub fn generate(&mut self,program: &Program) -> String {
        let mut out = String::new();
        for func in &program.functions {
            out.push_str(&self.gen_function(func));
        }
        out
    }

    fn gen_function(&mut self, func: &Function) -> String {
        let mut s = String::new();
        s.push_str(&format!(".globl {}\n", func.name));
        s.push_str(&format!("{}:\n", func.name));
        s.push_str("    push %rbp\n");
        s.push_str("    mov %rsp, %rbp\n");
        s.push_str("    sub $16, %rsp\n");       
        for stmt in &func.body {
            s.push_str(&self.gen_stmt(stmt));
        }
        s
    }

    fn gen_stmt(&mut self, stmt: &Stmt) -> String {
        match stmt {
            Stmt::Return(expr) => {
                let mut s = self.gen_expr(expr);
                s.push_str("    mov %rbp, %rsp\n");   
                s.push_str("    pop %rbp\n");         
                s.push_str("    ret\n");              
                s
            }
            Stmt::Decl { name, init } => {
                let mut s = self.gen_expr(init);        
                let offset = self.alloc_var(name);      
                s.push_str(&format!("    mov %eax, -{}(%rbp)\n", offset)); 
                s
            }
        }
    }

    fn gen_expr(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::Var(name) => {
                let offset = self.vars[name];
                format!("    mov -{}(%rbp), %eax\n", offset)
            }
            Expr::Number(n) => format!("    mov ${}, %eax\n", n),
            Expr::Binary { op, lhs, rhs } => {
                let mut s = self.gen_expr(lhs);
                s.push_str("    push %rax\n");          
                s.push_str(&self.gen_expr(rhs));        
                s.push_str("    pop %rcx\n");           
                match op {
                    crate::parser::BinOp::Add => s.push_str("    add %ecx, %eax\n"),
                    crate::parser::BinOp::Sub => {
                        s.push_str("    sub %eax, %ecx\n");   
                        s.push_str("    mov %ecx, %eax\n");   
                    }
                    crate::parser::BinOp::Mul => s.push_str("    imul %ecx, %eax\n"),
                    crate::parser::BinOp::Div => {
                        s.push_str("    mov %eax, %r8d\n");   
                        s.push_str("    mov %ecx, %eax\n");   
                        s.push_str("    cdq\n");              
                        s.push_str("    idiv %r8d\n");        
                    }
                }
                s
            }
        }
    }
}

