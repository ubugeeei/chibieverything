use crate::cpu::Cpu;
use crate::decode::Instruction;

/// Execute returns true if should halt
pub fn execute(cpu: &mut Cpu, inst: &Instruction) -> bool {
    match inst {
        Instruction::Lui { rd, imm } => {
            cpu.set_reg(*rd, *imm);
        }
        Instruction::Addi { rd, rs1, imm } => {
            let value = cpu.reg(*rs1).wrapping_add(*imm as u32);
            cpu.set_reg(*rd, value);
        }
        Instruction::Add { rd, rs1, rs2 } => {
            let value = cpu.reg(*rs1).wrapping_add(cpu.reg(*rs2));
            cpu.set_reg(*rd, value);
        }
        Instruction::Sb { rs1, rs2, imm } => {
            let addr = cpu.reg(*rs1).wrapping_add(*imm as u32);
            let value = cpu.reg(*rs2) as u8;
            cpu.memory.store8(addr, value);
        }
        Instruction::Jalr { rd, rs1, imm } => {
            let target = cpu.reg(*rs1).wrapping_add(*imm as u32) & !1;
            cpu.set_reg(*rd, cpu.pc.wrapping_add(4));
            cpu.pc = target.wrapping_sub(4); // step() will add 4
        }
        Instruction::Jal { rd, imm } => {
            cpu.set_reg(*rd, cpu.pc.wrapping_add(4));
            // pc will be incremented by 4 in step(), so subtract 4 here
            cpu.pc = cpu.pc.wrapping_add(*imm as u32).wrapping_sub(4);
        }
        Instruction::Beq { rs1, rs2, imm } => {
            if cpu.reg(*rs1) == cpu.reg(*rs2) {
                cpu.pc = cpu.pc.wrapping_add(*imm as u32).wrapping_sub(4);
            }
        }
        Instruction::Bne { rs1, rs2, imm } => {
            if cpu.reg(*rs1) != cpu.reg(*rs2) {
                cpu.pc = cpu.pc.wrapping_add(*imm as u32).wrapping_sub(4);
            }
        }
        Instruction::Ecall => {
            return true;
        }
        Instruction::Unknown(raw) => {
            eprintln!("Unknown instruction: {raw:#010X} at PC={:#010X}", cpu.pc);
            return true;
        }
    }
    false
}
