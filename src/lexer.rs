#[derive(Debug, Clone, PartialEq)]

pub enum Token {
    Int,          
    Return,       
    Ident(String),
    Number(i64),  
    LParen, RParen,
    LBrace, RBrace,
    Semicolon,
    Comma,
    Plus,
    Minus,
    Star,
    Equals,
    Slash,
    Percent,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    Lt, 
    Gt,
    Le,
    Ge,
    EqEq,
    Neq,
    Eof,
    If,
    While,
}

pub fn lex(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            ' ' | '\n' | '\t' | '\r' => { i += 1; }
            '(' => { tokens.push(Token::LParen); i += 1; }
            ')' => { tokens.push(Token::RParen); i += 1; }
            '{' => { tokens.push(Token::LBrace); i += 1; }
            '}' => { tokens.push(Token::RBrace); i += 1; }
            ';' => { tokens.push(Token::Semicolon); i += 1; }
            ',' => { tokens.push(Token::Comma); i += 1; }
            '+' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::PlusEq); i += 2;
                } else {
                    tokens.push(Token::Plus); i += 1;
                }
            }
            '-' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::MinusEq); i += 2;
                } else {
                    tokens.push(Token::Minus); i += 1;
                }
            }
            '*' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::StarEq); i += 2;
                } else {
                    tokens.push(Token::Star); i += 1;
                }
            }
            '/' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::SlashEq); i += 2;
                } else {
                    tokens.push(Token::Slash); i += 1;
                }
            }
            '%' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::PercentEq); i += 2;
                } else {
                    tokens.push(Token::Percent); i += 1;
                }
            }
            '=' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::EqEq); i += 2;
                } else {
                    tokens.push(Token::Equals); i += 1;
                }
            }
            '<' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::Le); i += 2;
                } else {
                    tokens.push(Token::Lt); i += 1;
                }
            }
            '>' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::Ge); i += 2;
                } else {
                    tokens.push(Token::Gt); i += 1;
                }
            }
            '!' => {
                if i + 1 < bytes.len() && bytes[i+1] == b'=' {
                    tokens.push(Token::Neq); i += 2;
                } else {
                    panic!("unexpected char: !");
                }
            }
            '0'..='9' => {
                let start = i;
                while i < bytes.len() && (bytes[i] as char).is_ascii_digit() { i += 1; }
                let n: i64 = source[start..i].parse().unwrap();
                tokens.push(Token::Number(n));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let start = i;
                while i < bytes.len()
                    && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_')
                { i += 1; }
                let word = &source[start..i];
                tokens.push(match word {
                    "int" => Token::Int,
                    "return" => Token::Return,
                    "if" => Token::If,
                    "while" => Token::While,
                    _ => Token::Ident(word.to_string()),
                });
            }
            other => panic!("unexpected char: {other}"),
        }
    }

    tokens.push(Token::Eof);
    tokens
}
