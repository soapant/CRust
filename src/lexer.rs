#[derive(Debug, Clone, PartialEq)]

pub enum Token {
    Int,          // keyword `int`
    Return,       // keyword `return`
    Ident(String),// variable/function names
    Number(i64),  // integer literals
    LParen, RParen,
    LBrace, RBrace,
    Semicolon,
    Eof,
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
                    _ => Token::Ident(word.to_string()),
                });
            }
            other => panic!("unexpected char: {other}"),
        }
    }

    tokens.push(Token::Eof);
    tokens
}
