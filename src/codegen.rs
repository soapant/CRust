use crate::parser::{Program, Function, Stmt, Expr,CmpOp};
use std::collections::HashMap;

pub struct Codegen {
    next_offset: usize,            
    vars: std::collections::HashMap<String, usize>,
    next_label: usize, 
}

impl Codegen {
    pub fn new() -> Self {
        Codegen { next_offset: 1, vars: HashMap::new(), next_label: 0 }
    }

    fn new_label(&mut self) -> usize {
        let l = self.next_label;
        self.next_label += 1;
        l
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
        self.vars.clear();
        self.next_offset = 1;
        let mut s = String::new();
        s.push_str(&format!(".globl {}\n", func.name));
        s.push_str(&format!("{}:\n", func.name));
        s.push_str("    push %rbp\n");
        s.push_str("    mov %rsp, %rbp\n");
        s.push_str("    sub $16, %rsp\n");
        for (i, param) in func.params.iter().enumerate() {
            let offset = self.alloc_var(param);
            let reg = ["%edi", "%esi", "%edx", "%ecx", "%r8d", "%r9d"][i];
            s.push_str(&format!("    mov {}, -{}(%rbp)\n", reg, offset));
        }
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
            Stmt::If { cond, then } => {
                let end = self.new_label();
                let mut s = self.gen_expr(cond);        
                s.push_str("    cmp $0, %eax\n");       
                s.push_str(&format!("    je .L_end_{}\n", end));   
                s.push_str(&self.gen_stmt(then));
                s.push_str(&format!(".L_end_{}:\n", end));
                s
            }
            Stmt::While { cond, body } => {
                let start = self.new_label();
                let end = self.new_label();
                let mut s = String::new();
                s.push_str(&format!(".L_start_{}:\n", start));
                s.push_str(&self.gen_expr(cond));          
                s.push_str("    cmp $0, %eax\n");
                s.push_str(&format!("    je .L_end_{}\n", end));   
                s.push_str(&self.gen_stmt(body));           
                s.push_str(&format!("    jmp .L_start_{}\n", start)); 
                s.push_str(&format!(".L_end_{}:\n", end));
                s
            }
            Stmt::Block(stmts) => {
                let mut s = String::new();
                for st in stmts {
                    s.push_str(&self.gen_stmt(st));
                }
                s
            }
            Stmt::ExprStmt(expr) => self.gen_expr(expr),
            Stmt::Assign { name, expr } => {
                let mut s = self.gen_expr(expr);                    
                let offset = self.vars[name];                       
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
            Expr::Neg(inner) => {
                let mut s = self.gen_expr(inner);
                s.push_str("    neg %eax\n");
                s
            }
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
                    crate::parser::BinOp::Div | crate::parser::BinOp::Mod => {
                        s.push_str("    mov %eax, %r8d\n");
                        s.push_str("    mov %ecx, %eax\n");
                        s.push_str("    cdq\n");
                        s.push_str("    idiv %r8d\n");
                        if *op == crate::parser::BinOp::Mod {
                            s.push_str("    mov %edx, %eax\n");
                        }
                    }
                }
                s
            }
            Expr::Compare { op, lhs, rhs } => {
                let mut s = self.gen_expr(lhs);
                s.push_str("    push %rax\n");
                s.push_str(&self.gen_expr(rhs));
                s.push_str("    pop %rcx\n");
                s.push_str("    cmp %eax, %ecx\n");     
                match op {
                    CmpOp::Lt => s.push_str("    setl %al\n"),    
                    CmpOp::Gt => s.push_str("    setg %al\n"),
                    CmpOp::Le => s.push_str("    setle %al\n"),
                    CmpOp::Ge => s.push_str("    setge %al\n"),
                    CmpOp::Eq => s.push_str("    sete %al\n"),
                    CmpOp::Neq => s.push_str("    setne %al\n"),
                }
                s.push_str("    movzbl %al, %eax\n");    
                s
            }
            Expr::Call { name, args } => {
                let mut s = String::new();
                for arg in args {
                    s.push_str(&self.gen_expr(arg));
                    s.push_str("    push %rax\n");
                }
                for i in (0..args.len()).rev() {
                    let reg = ["%edi", "%esi", "%edx", "%ecx", "%r8d", "%r9d"][i];
                    s.push_str("    pop %rax\n");
                    s.push_str(&format!("    mov %eax, {}\n", reg));
                }
                s.push_str(&format!("    call {}\n", name));
                s
            }
        }
    }
}

