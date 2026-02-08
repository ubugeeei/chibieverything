use chibiriscv::cpu::Cpu;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        // Load and run a binary file (e.g., chibios binary)
        let path = &args[1];
        let binary = std::fs::read(path).expect("failed to read binary");
        let mut cpu = Cpu::new();
        cpu.load_program(&binary, 0x80000000);
        println!("=== chibiriscv ===");
        println!("Loading binary: {path} ({} bytes)", binary.len());
        cpu.run();
        let output = cpu.memory.uart_output_str();
        if !output.is_empty() {
            println!("UART output: {output}");
        }
        cpu.dump_regs();
    } else {
        // Demo: addi x1, x0, 42
        let mut cpu = Cpu::new();
        let program: [u8; 8] = {
            let mut buf = [0u8; 8];
            buf[0..4].copy_from_slice(&0x02A00093_u32.to_le_bytes()); // addi x1, x0, 42
            buf[4..8].copy_from_slice(&0x00000073_u32.to_le_bytes()); // ecall (halt)
            buf
        };
        cpu.memory.load_program(&program, 0);

        println!("=== chibiriscv ===");
        println!("Program: addi x1, x0, 42; ecall");
        cpu.run();
        println!("After execution:");
        cpu.dump_regs();
        println!("PC = {:#010X}", cpu.pc);
    }
}
