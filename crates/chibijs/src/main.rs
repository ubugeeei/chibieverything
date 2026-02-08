use chibijs::interpreter::interpret;
use chibijs::lexer::tokenize;
use chibijs::parser::parse;
use chibijs::runtime::Environment;

fn main() {
    let source = "let x = 1 + 2;";

    println!("=== chibijs ===");
    println!("Source: {source}");
    println!();

    let tokens = tokenize(source).expect("tokenize failed");
    let program = parse(tokens).expect("parse failed");
    let mut env = Environment::new();
    let result = interpret(&program, &mut env).expect("runtime error");

    println!("Result: {result}");
    println!("x = {}", env.get("x").unwrap());
}
