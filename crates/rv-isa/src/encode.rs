//! Instruction encoding for RV32IM.

use crate::format::*;
use crate::instruction::Instruction;

/// Encodes an `Instruction` into a 32-bit RISC-V machine word.
pub fn encode(inst: &Instruction) -> u32 {
    match *inst {
        // --- RV32I Base ---
        Instruction::Add { rd, rs1, rs2 } => pack_r(0x33, 0b000, 0x00, rd, rs1, rs2),
        Instruction::Sub { rd, rs1, rs2 } => pack_r(0x33, 0b000, 0x20, rd, rs1, rs2),
        Instruction::Sll { rd, rs1, rs2 } => pack_r(0x33, 0b001, 0x00, rd, rs1, rs2),
        Instruction::Slt { rd, rs1, rs2 } => pack_r(0x33, 0b010, 0x00, rd, rs1, rs2),
        Instruction::Sltu { rd, rs1, rs2 } => pack_r(0x33, 0b011, 0x00, rd, rs1, rs2),
        Instruction::Xor { rd, rs1, rs2 } => pack_r(0x33, 0b100, 0x00, rd, rs1, rs2),
        Instruction::Srl { rd, rs1, rs2 } => pack_r(0x33, 0b101, 0x00, rd, rs1, rs2),
        Instruction::Sra { rd, rs1, rs2 } => pack_r(0x33, 0b101, 0x20, rd, rs1, rs2),
        Instruction::Or { rd, rs1, rs2 } => pack_r(0x33, 0b110, 0x00, rd, rs1, rs2),
        Instruction::And { rd, rs1, rs2 } => pack_r(0x33, 0b111, 0x00, rd, rs1, rs2),

        Instruction::Addi { rd, rs1, imm } => pack_i(0x13, 0b000, rd, rs1, imm),
        Instruction::Slti { rd, rs1, imm } => pack_i(0x13, 0b010, rd, rs1, imm),
        Instruction::Sltiu { rd, rs1, imm } => pack_i(0x13, 0b011, rd, rs1, imm),
        Instruction::Xori { rd, rs1, imm } => pack_i(0x13, 0b100, rd, rs1, imm),
        Instruction::Ori { rd, rs1, imm } => pack_i(0x13, 0b110, rd, rs1, imm),
        Instruction::Andi { rd, rs1, imm } => pack_i(0x13, 0b111, rd, rs1, imm),
        Instruction::Slli { rd, rs1, shamt } => pack_i(0x13, 0b001, rd, rs1, (shamt & 0x1f) as i32),
        Instruction::Srli { rd, rs1, shamt } => pack_i(0x13, 0b101, rd, rs1, (shamt & 0x1f) as i32),
        Instruction::Srai { rd, rs1, shamt } => {
            pack_i(0x13, 0b101, rd, rs1, ((shamt & 0x1f) | 0x400) as i32)
        }

        Instruction::Lui { rd, imm } => pack_u(0x37, rd, imm),
        Instruction::Auipc { rd, imm } => pack_u(0x17, rd, imm),

        Instruction::Jal { rd, offset } => pack_j(0x6f, rd, offset),
        Instruction::Jalr { rd, rs1, offset } => pack_i(0x67, 0b000, rd, rs1, offset),

        Instruction::Beq { rs1, rs2, offset } => pack_b(0x63, 0b000, rs1, rs2, offset),
        Instruction::Bne { rs1, rs2, offset } => pack_b(0x63, 0b001, rs1, rs2, offset),
        Instruction::Blt { rs1, rs2, offset } => pack_b(0x63, 0b100, rs1, rs2, offset),
        Instruction::Bge { rs1, rs2, offset } => pack_b(0x63, 0b101, rs1, rs2, offset),
        Instruction::Bltu { rs1, rs2, offset } => pack_b(0x63, 0b110, rs1, rs2, offset),
        Instruction::Bgeu { rs1, rs2, offset } => pack_b(0x63, 0b111, rs1, rs2, offset),

        Instruction::Lb { rd, rs1, offset } => pack_i(0x03, 0b000, rd, rs1, offset),
        Instruction::Lh { rd, rs1, offset } => pack_i(0x03, 0b001, rd, rs1, offset),
        Instruction::Lw { rd, rs1, offset } => pack_i(0x03, 0b010, rd, rs1, offset),
        Instruction::Lbu { rd, rs1, offset } => pack_i(0x03, 0b100, rd, rs1, offset),
        Instruction::Lhu { rd, rs1, offset } => pack_i(0x03, 0b101, rd, rs1, offset),

        Instruction::Sb { rs1, rs2, offset } => pack_s(0x23, 0b000, rs1, rs2, offset),
        Instruction::Sh { rs1, rs2, offset } => pack_s(0x23, 0b001, rs1, rs2, offset),
        Instruction::Sw { rs1, rs2, offset } => pack_s(0x23, 0b010, rs1, rs2, offset),

        Instruction::Ecall => 0x0000_0073,
        Instruction::Ebreak => 0x0010_0073,
        Instruction::Fence { pred, succ } => {
            let imm = (((pred & 0xf) as i32) << 4) | ((succ & 0xf) as i32);
            pack_i(
                0x0f,
                0b000,
                crate::Register::ZERO,
                crate::Register::ZERO,
                imm,
            )
        }
        Instruction::FenceI => pack_i(0x0f, 0b001, crate::Register::ZERO, crate::Register::ZERO, 0),

        // --- RV32M Extension ---
        Instruction::Mul { rd, rs1, rs2 } => pack_r(0x33, 0b000, 0x01, rd, rs1, rs2),
        Instruction::Mulh { rd, rs1, rs2 } => pack_r(0x33, 0b001, 0x01, rd, rs1, rs2),
        Instruction::Mulhsu { rd, rs1, rs2 } => pack_r(0x33, 0b010, 0x01, rd, rs1, rs2),
        Instruction::Mulhu { rd, rs1, rs2 } => pack_r(0x33, 0b011, 0x01, rd, rs1, rs2),
        Instruction::Div { rd, rs1, rs2 } => pack_r(0x33, 0b100, 0x01, rd, rs1, rs2),
        Instruction::Divu { rd, rs1, rs2 } => pack_r(0x33, 0b101, 0x01, rd, rs1, rs2),
        Instruction::Rem { rd, rs1, rs2 } => pack_r(0x33, 0b110, 0x01, rd, rs1, rs2),
        Instruction::Remu { rd, rs1, rs2 } => pack_r(0x33, 0b111, 0x01, rd, rs1, rs2),
    }
}
