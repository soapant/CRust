pub fn compile_file(source: &str){
    let tokens = crate::lexer::lex(source);
    let mut parser = crate::parser::Parser::new(tokens);
    let program = parser.parse_program();
    let mut code_gen = crate::codegen::Codegen::new();
    let asm = code_gen.generate(&program);
    std::fs::write("out.s", &asm).unwrap();

    let status = std::process::Command::new("gcc")
        .args(["out.s", "-o", "out"])
        .status()
        .expect("failed to run gcc");
    if !status.success() {
        panic!("gcc failed");
    }
}
