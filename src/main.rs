mod lexer;
mod compiler;
mod parser;
mod codegen;

fn print_usage() {
  println!("Usage: ./rustc {{file_path}} [options]");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 1 {
        print_usage();
        return Ok(())
    }
    let content = std::fs::read_to_string(&args[1])?;
    compiler::compile_file(&content);
    Ok(())
}
