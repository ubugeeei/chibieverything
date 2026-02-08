/// Decoded RISC-V instruction
#[derive(Debug, PartialEq)]
pub enum Instruction {
    /// LUI rd, imm
    Lui { rd: u8, imm: u32 },
    /// ADDI rd, rs1, imm
    Addi { rd: u8, rs1: u8, imm: i32 },
    /// ADD rd, rs1, rs2
    Add { rd: u8, rs1: u8, rs2: u8 },
    /// SB rs2, offset(rs1)
    Sb { rs1: u8, rs2: u8, imm: i32 },
    /// JAL rd, offset
    Jal { rd: u8, imm: i32 },
    /// BEQ rs1, rs2, offset
    Beq { rs1: u8, rs2: u8, imm: i32 },
    /// BNE rs1, rs2, offset
    Bne { rs1: u8, rs2: u8, imm: i32 },
    /// JALR rd, rs1, offset
    Jalr { rd: u8, rs1: u8, imm: i32 },
    /// ECALL
    Ecall,
    /// Unknown / unimplemented instruction
    Unknown(u32),
}

/// Decode a 32-bit RISC-V instruction
pub fn decode(inst: u32) -> Instruction {
    let opcode = inst & 0x7F;

    match opcode {
        // LUI
        0b0110111 => {
            let rd = ((inst >> 7) & 0x1F) as u8;
            let imm = inst & 0xFFFFF000;
            Instruction::Lui { rd, imm }
        }
        // JAL
        0b1101111 => {
            let rd = ((inst >> 7) & 0x1F) as u8;
            let imm20 = ((inst >> 31) & 1) << 20;
            let imm10_1 = ((inst >> 21) & 0x3FF) << 1;
            let imm11 = ((inst >> 20) & 1) << 11;
            let imm19_12 = ((inst >> 12) & 0xFF) << 12;
            let imm = imm20 | imm19_12 | imm11 | imm10_1;
            let imm = ((imm as i32) << 11) >> 11; // sign extend
            Instruction::Jal { rd, imm }
        }
        // BRANCH
        0b1100011 => {
            let funct3 = (inst >> 12) & 0x07;
            let rs1 = ((inst >> 15) & 0x1F) as u8;
            let rs2 = ((inst >> 20) & 0x1F) as u8;
            let imm12 = ((inst >> 31) & 1) << 12;
            let imm10_5 = ((inst >> 25) & 0x3F) << 5;
            let imm4_1 = ((inst >> 8) & 0xF) << 1;
            let imm11 = ((inst >> 7) & 1) << 11;
            let imm = imm12 | imm11 | imm10_5 | imm4_1;
            let imm = ((imm as i32) << 19) >> 19; // sign extend
            match funct3 {
                0b000 => Instruction::Beq { rs1, rs2, imm },
                0b001 => Instruction::Bne { rs1, rs2, imm },
                _ => Instruction::Unknown(inst),
            }
        }
        // JALR
        0b1100111 => {
            let rd = ((inst >> 7) & 0x1F) as u8;
            let rs1 = ((inst >> 15) & 0x1F) as u8;
            let imm = (inst as i32) >> 20;
            Instruction::Jalr { rd, rs1, imm }
        }
        // I-type: OP-IMM
        0b0010011 => {
            let rd = ((inst >> 7) & 0x1F) as u8;
            let funct3 = (inst >> 12) & 0x07;
            let rs1 = ((inst >> 15) & 0x1F) as u8;
            let imm = (inst as i32) >> 20; // sign-extended

            match funct3 {
                0b000 => Instruction::Addi { rd, rs1, imm },
                _ => Instruction::Unknown(inst),
            }
        }
        // R-type: OP
        0b0110011 => {
            let rd = ((inst >> 7) & 0x1F) as u8;
            let funct3 = (inst >> 12) & 0x07;
            let rs1 = ((inst >> 15) & 0x1F) as u8;
            let rs2 = ((inst >> 20) & 0x1F) as u8;
            let funct7 = inst >> 25;
            match (funct3, funct7) {
                (0b000, 0b0000000) => Instruction::Add { rd, rs1, rs2 },
                _ => Instruction::Unknown(inst),
            }
        }
        // S-type: STORE
        0b0100011 => {
            let funct3 = (inst >> 12) & 0x07;
            let rs1 = ((inst >> 15) & 0x1F) as u8;
            let rs2 = ((inst >> 20) & 0x1F) as u8;
            let imm_low = (inst >> 7) & 0x1F;
            let imm_high = (inst >> 25) & 0x7F;
            let imm = (imm_high << 5) | imm_low;
            let imm = ((imm as i32) << 20) >> 20; // sign extend
            match funct3 {
                0b000 => Instruction::Sb { rs1, rs2, imm },
                _ => Instruction::Unknown(inst),
            }
        }
        // SYSTEM
        0b1110011 => {
            if inst == 0x00000073 {
                Instruction::Ecall
            } else {
                Instruction::Unknown(inst)
            }
        }
        _ => Instruction::Unknown(inst),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_addi() {
        // addi x1, x0, 42  =>  0x02A00093
        let inst = 0x02A00093;
        assert_eq!(
            decode(inst),
            Instruction::Addi {
                rd: 1,
                rs1: 0,
                imm: 42,
            }
        );
    }

    #[test]
    fn decode_ecall() {
        assert_eq!(decode(0x00000073), Instruction::Ecall);
    }
}
