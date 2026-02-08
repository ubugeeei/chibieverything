use crate::parser::{Expr, Function, Program, Stmt};

/// Generate RISC-V assembly text
pub fn generate(program: &Program) -> String {
    let mut output = String::new();
    for func in &program.functions {
        output.push_str(&gen_function(func));
    }
    output
}

/// Generate raw RISC-V binary instructions that can run on chibiriscv
pub fn generate_binary(program: &Program) -> Vec<u8> {
    let mut code = Vec::new();
    for func in &program.functions {
        gen_function_binary(func, &mut code);
    }
    code
}

fn gen_function(func: &Function) -> String {
    let mut out = String::new();
    out.push_str(&format!("  .globl {}\n", func.name));
    out.push_str(&format!("{}:\n", func.name));
    for stmt in &func.body {
        out.push_str(&gen_stmt(stmt));
    }
    out
}

fn gen_function_binary(func: &Function, code: &mut Vec<u8>) {
    for stmt in &func.body {
        gen_stmt_binary(stmt, code);
    }
}

fn gen_stmt(stmt: &Stmt) -> String {
    match stmt {
        Stmt::Return(expr) => {
            let mut out = gen_expr(expr);
            out.push_str("  ret\n");
            out
        }
    }
}

fn gen_stmt_binary(stmt: &Stmt, code: &mut Vec<u8>) {
    match stmt {
        Stmt::Return(expr) => {
            gen_expr_binary(expr, code);
            // ecall to halt (return from main = program exit)
            code.extend_from_slice(&0x00000073_u32.to_le_bytes());
        }
    }
}

fn gen_expr(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => format!("  li a0, {n}\n"),
    }
}

fn gen_expr_binary(expr: &Expr, code: &mut Vec<u8>) {
    match expr {
        Expr::Number(n) => {
            // addi a0, x0, n  (a0 = x10)
            // I-type: imm[11:0] | rs1(x0=0) | funct3(000) | rd(x10) | opcode
            let n = *n as i32;
            let imm = (n & 0xFFF) as u32;
            let rs1: u32 = 0; // x0
            let funct3: u32 = 0b000;
            let rd: u32 = 10; // a0
            let inst: u32 = (imm << 20) | (rs1 << 15) | (funct3 << 12) | (rd << 7) | 0b0010011;
            code.extend_from_slice(&inst.to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;
    use crate::parser::parse;

    #[test]
    fn codegen_return_42() {
        let tokens = tokenize("int main() { return 42; }").unwrap();
        let program = parse(tokens).unwrap();
        let asm = generate(&program);
        assert_eq!(asm, "  .globl main\nmain:\n  li a0, 42\n  ret\n");
    }

    #[test]
    fn codegen_binary_return_42() {
        let tokens = tokenize("int main() { return 42; }").unwrap();
        let program = parse(tokens).unwrap();
        let binary = generate_binary(&program);
        // addi a0, x0, 42 = 0x02A00513
        assert_eq!(
            u32::from_le_bytes(binary[0..4].try_into().unwrap()),
            0x02A00513
        );
    }
}
