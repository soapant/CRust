use crate::lexer::Token;

#[derive(Debug, Clone)]
pub enum Expr {
    Number(i64),
    Binary { op: BinOp, lhs: Box<Expr>, rhs: Box<Expr> },
    Compare { op: CmpOp, lhs: Box<Expr>, rhs: Box<Expr> },
    Call { name: String, args: Vec<Expr> }, 
    Neg(Box<Expr>),
    Var(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CmpOp { Lt, Gt, Le, Ge, Eq, Neq }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp { Add, Sub, Mul, Div, Mod }

#[derive(Debug, Clone)]
pub enum Stmt {
    Return(Expr),
    Decl { name: String, init: Expr },
    Assign { name: String, expr: Expr },
    If { cond: Expr, then: Box<Stmt> },
    While { cond: Expr, body: Box<Stmt> },
    Block(Vec<Stmt>),
    ExprStmt(Expr),
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub body: Vec<Stmt>,
    pub params: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub functions: Vec<Function>,
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn peek2(&self) -> &Token {
        self.tokens.get(self.pos + 1).unwrap_or_else(|| self.peek())
    }

    fn bump(&mut self) -> Token {
        let t = self.tokens[self.pos].clone();
        self.pos += 1;
        t
    }

    fn expect(&mut self, expected: Token) {
        let got = self.bump();
        if got != expected {
            panic!("expected {:?}, got {:?}", expected, got);
        }
    }

    pub fn parse_program(&mut self) -> Program {
        let mut functions = Vec::new();
        while *self.peek() != Token::Eof {
            functions.push(self.parse_function());
        }
        self.expect(Token::Eof);
        Program { functions }
    }

    fn parse_function(&mut self) -> Function {
        self.expect(Token::Int);
        let name = match self.bump() {
            Token::Ident(s) => s,
            other => panic!("expected function name, got {:?}", other),
        };
        self.expect(Token::LParen);
        let mut params = Vec::new();
        if *self.peek() != Token::RParen {
            loop {
                self.expect(Token::Int);
                match self.bump() {
                    Token::Ident(s) => params.push(s),
                    other => panic!("expected parameter name, got {:?}", other),
                }
                if *self.peek() == Token::Comma { self.bump(); } else { break; }
            }
        }
        self.expect(Token::RParen);
        self.expect(Token::LBrace);
        let mut body = Vec::new();
        while *self.peek() != Token::RBrace {
            body.push(self.parse_statement());
        }
        self.expect(Token::RBrace);
        Function { name, body, params }
    }

    fn parse_statement(&mut self) -> Stmt {
        match self.peek() {
            Token::Return => {
                self.bump();
                let expr = self.parse_expr();
                self.expect(Token::Semicolon);
                Stmt::Return(expr)
            }
            Token::Int => {
                self.bump();
                let name = match self.bump() {
                    Token::Ident(s) => s,
                    other => panic!("expected variable name, got {:?}", other),
                };
                self.expect(Token::Equals);
                let init = self.parse_expr();
                self.expect(Token::Semicolon);
                Stmt::Decl { name, init }
            }
            Token::If => {
                self.bump();
                self.expect(Token::LParen);
                let cond = self.parse_expr();       
                self.expect(Token::RParen);
                let then = Box::new(self.parse_statement());
                Stmt::If { cond, then }
            }
            Token::While => {
                self.bump();
                self.expect(Token::LParen);
                let cond = self.parse_expr();
                self.expect(Token::RParen);
                let body = Box::new(self.parse_statement());
                Stmt::While { cond, body }
            }
            Token::LBrace => {
                self.bump();
                let mut stmts = Vec::new();
                while *self.peek() != Token::RBrace {
                    stmts.push(self.parse_statement());
                }
                self.expect(Token::RBrace);
                Stmt::Block(stmts)
            }
            Token::Ident(_) => {
                let is_call = *self.peek2() == Token::LParen;
                if is_call {
                    let expr = self.parse_expr();
                    self.expect(Token::Semicolon);
                    Stmt::ExprStmt(expr)
                } else {
                    let name = match self.bump() {
                        Token::Ident(s) => s,
                        other => panic!("expected variable name, got {:?}", other),
                    };
                    let expr = match self.bump() {
                        Token::Equals => self.parse_expr(),
                        Token::PlusEq => self.compound(BinOp::Add, &name),
                        Token::MinusEq => self.compound(BinOp::Sub, &name),
                        Token::StarEq => self.compound(BinOp::Mul, &name),
                        Token::SlashEq => self.compound(BinOp::Div, &name),
                        Token::PercentEq => self.compound(BinOp::Mod, &name),
                        other => panic!("expected assignment operator, got {:?}", other),
                    };
                    self.expect(Token::Semicolon);
                    Stmt::Assign { name, expr }
                }
            }
            other => panic!("expected statement, got {:?}", other),
        }
    }

    fn compound(&mut self, op: BinOp, name: &str) -> Expr {
        let rhs = self.parse_expr();
        Expr::Binary {
            op,
            lhs: Box::new(Expr::Var(name.to_string())),
            rhs: Box::new(rhs),
        }
    }

    fn parse_expr(&mut self) -> Expr {
        let left = self.parse_add();
        let op = match self.peek() {
            Token::Lt => CmpOp::Lt,
            Token::Gt => CmpOp::Gt,
            Token::Le => CmpOp::Le,
            Token::Ge => CmpOp::Ge,
            Token::EqEq => CmpOp::Eq,
            Token::Neq => CmpOp::Neq,
            _ => return left,          
        };
        self.bump();
        let right = self.parse_add();
        Expr::Compare { op, lhs: Box::new(left), rhs: Box::new(right) }
    }

    fn parse_add(&mut self) -> Expr {
        let mut left = self.parse_term();
        loop {
            let op = match self.peek() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.bump();
            let right = self.parse_term();
            left = Expr::Binary { op, lhs: Box::new(left), rhs: Box::new(right) };
        }
        left
    }

    fn parse_term(&mut self) -> Expr {
        let mut left = self.parse_factor();
        loop {
            let op = match self.peek() {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Percent => BinOp::Mod,
                _ => break,
            };
            self.bump();
            let right = self.parse_factor();
            left = Expr::Binary { op, lhs: Box::new(left), rhs: Box::new(right) };
        }
        left
    }

    fn parse_factor(&mut self) -> Expr {
        match self.bump() {
            Token::Minus => Expr::Neg(Box::new(self.parse_factor())),
            Token::Plus => self.parse_factor(),
            Token::Number(n) => Expr::Number(n),
            Token::Ident(name) => {
                if *self.peek() == Token::LParen {
                    self.bump();
                    let mut args = Vec::new();
                    if *self.peek() != Token::RParen {
                        loop {
                            args.push(self.parse_expr());
                            if *self.peek() == Token::Comma { self.bump(); } else { break; }
                        }
                    }
                    self.expect(Token::RParen);
                    Expr::Call { name, args }
                } else {
                    Expr::Var(name)
                }
            }
            Token::LParen => {
                let e = self.parse_expr();
                self.expect(Token::RParen);
                e
            }
            other => panic!("expected expression, got {:?}", other),
        }
    }
}
