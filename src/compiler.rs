
pub fn compile_file(source: &str){
    let tokens = crate::lexer::lex(source);
    println!("{tokens:?}");
}
