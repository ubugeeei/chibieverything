use crate::decode;
use crate::execute;
use crate::memory::Memory;

const NUM_REGS: usize = 32;

pub struct Cpu {
    regs: [u32; NUM_REGS],
    pub pc: u32,
    pub memory: Memory,
    pub halted: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            regs: [0; NUM_REGS],
            pc: 0,
            memory: Memory::new(),
            halted: false,
        }
    }

    pub fn reg(&self, index: u8) -> u32 {
        self.regs[index as usize]
    }

    pub fn set_reg(&mut self, index: u8, value: u32) {
        if index != 0 {
            // x0 is always zero
            self.regs[index as usize] = value;
        }
    }

    /// Fetch, decode, and execute one instruction. Returns true if halted.
    pub fn step(&mut self) -> bool {
        let raw = self.memory.load32(self.pc);
        let inst = decode::decode(raw);
        let halt = execute::execute(self, &inst);
        self.pc += 4;
        if halt {
            self.halted = true;
        }
        halt
    }

    /// Run until halt (ECALL or unknown instruction)
    pub fn run(&mut self) {
        while !self.step() {}
    }

    /// Load an ELF binary's raw code at the given base address and set PC
    pub fn load_program(&mut self, program: &[u8], base: u32) {
        self.memory.load_program(program, base);
        self.pc = base;
    }

    pub fn dump_regs(&self) {
        for i in 0..NUM_REGS {
            if self.regs[i] != 0 {
                println!("x{i:02} = {:#010X} ({})", self.regs[i], self.regs[i]);
            }
        }
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x0_is_always_zero() {
        let mut cpu = Cpu::new();
        cpu.set_reg(0, 42);
        assert_eq!(cpu.reg(0), 0);
    }

    #[test]
    fn step_addi() {
        let mut cpu = Cpu::new();
        // addi x1, x0, 42  =>  0x02A00093
        let program: [u8; 4] = 0x02A00093_u32.to_le_bytes();
        cpu.memory.load_program(&program, 0);
        cpu.step();
        assert_eq!(cpu.reg(1), 42);
        assert_eq!(cpu.pc, 4);
    }

    #[test]
    fn run_program_with_ecall() {
        let mut cpu = Cpu::new();
        // addi x1, x0, 10
        // ecall
        let program: Vec<u8> = [0x00A00093_u32, 0x00000073_u32]
            .iter()
            .flat_map(|i| i.to_le_bytes())
            .collect();
        cpu.memory.load_program(&program, 0);
        cpu.run();
        assert_eq!(cpu.reg(1), 10);
        assert!(cpu.halted);
    }
}
