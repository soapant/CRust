pub fn compile_file(source: &str){
    let tokens = crate::lexer::lex(source);
    let mut parser = crate::parser::Parser::new(tokens);
    let program = parser.parse_program();
    let asm = crate::codegen::generate(&program);
    println!("{asm}");
}
