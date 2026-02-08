use chibicc::codegen::{generate, generate_binary};
use chibicc::lexer::tokenize;
use chibicc::parser::parse;
use chibiriscv::cpu::Cpu;

fn main() {
    let source = "int main() { return 42; }";

    println!("=== chibicc ===");
    println!("Source: {source}");
    println!();

    let tokens = tokenize(source).expect("tokenize failed");
    let program = parse(tokens).expect("parse failed");

    // Assembly output
    let asm = generate(&program);
    println!("Generated assembly:");
    println!("{asm}");

    // Binary output → run on chibiriscv
    let binary = generate_binary(&program);
    println!("Running on chibiriscv...");
    let mut cpu = Cpu::new();
    cpu.memory.load_program(&binary, 0);
    cpu.run();
    println!("  a0 (return value) = {}", cpu.reg(10));
}
