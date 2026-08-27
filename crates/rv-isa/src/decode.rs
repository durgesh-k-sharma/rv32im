//! Instruction decoding for RV32IM.

use crate::error::DecodeError;
use crate::format::*;
use crate::instruction::Instruction;

/// Decodes a 32-bit RISC-V machine word into an `Instruction`.
///
/// This is a total function and will return `Err(DecodeError)` on invalid bit patterns without panicking.
pub fn decode(word: u32) -> Result<Instruction, DecodeError> {
    let op = opcode(word);
    match op {
        // LUI: U-type
        0x37 => {
            let rd = rd(word);
            let imm = imm_u(word);
            Ok(Instruction::Lui { rd, imm })
        }

        // AUIPC: U-type
        0x17 => {
            let rd = rd(word);
            let imm = imm_u(word);
            Ok(Instruction::Auipc { rd, imm })
        }

        // JAL: J-type
        0x6f => {
            let rd = rd(word);
            let offset = imm_j(word);
            Ok(Instruction::Jal { rd, offset })
        }

        // JALR: I-type
        0x67 => {
            let f3 = funct3(word);
            if f3 != 0b000 {
                return Err(DecodeError::InvalidFunct3 {
                    opcode: op,
                    funct3: f3,
                });
            }
            let rd = rd(word);
            let rs1 = rs1(word);
            let offset = imm_i(word);
            Ok(Instruction::Jalr { rd, rs1, offset })
        }

        // BRANCH: B-type
        0x63 => {
            let f3 = funct3(word);
            let rs1 = rs1(word);
            let rs2 = rs2(word);
            let offset = imm_b(word);
            match f3 {
                0b000 => Ok(Instruction::Beq { rs1, rs2, offset }),
                0b001 => Ok(Instruction::Bne { rs1, rs2, offset }),
                0b100 => Ok(Instruction::Blt { rs1, rs2, offset }),
                0b101 => Ok(Instruction::Bge { rs1, rs2, offset }),
                0b110 => Ok(Instruction::Bltu { rs1, rs2, offset }),
                0b111 => Ok(Instruction::Bgeu { rs1, rs2, offset }),
                _ => Err(DecodeError::InvalidFunct3 {
                    opcode: op,
                    funct3: f3,
                }),
            }
        }

        // LOAD: I-type
        0x03 => {
            let f3 = funct3(word);
            let rd = rd(word);
            let rs1 = rs1(word);
            let offset = imm_i(word);
            match f3 {
                0b000 => Ok(Instruction::Lb { rd, rs1, offset }),
                0b001 => Ok(Instruction::Lh { rd, rs1, offset }),
                0b010 => Ok(Instruction::Lw { rd, rs1, offset }),
                0b100 => Ok(Instruction::Lbu { rd, rs1, offset }),
                0b101 => Ok(Instruction::Lhu { rd, rs1, offset }),
                _ => Err(DecodeError::InvalidFunct3 {
                    opcode: op,
                    funct3: f3,
                }),
            }
        }

        // STORE: S-type
        0x23 => {
            let f3 = funct3(word);
            let rs1 = rs1(word);
            let rs2 = rs2(word);
            let offset = imm_s(word);
            match f3 {
                0b000 => Ok(Instruction::Sb { rs1, rs2, offset }),
                0b001 => Ok(Instruction::Sh { rs1, rs2, offset }),
                0b010 => Ok(Instruction::Sw { rs1, rs2, offset }),
                _ => Err(DecodeError::InvalidFunct3 {
                    opcode: op,
                    funct3: f3,
                }),
            }
        }

        // OP-IMM: I-type
        0x13 => {
            let f3 = funct3(word);
            let rd = rd(word);
            let rs1 = rs1(word);
            let imm = imm_i(word);
            match f3 {
                0b000 => Ok(Instruction::Addi { rd, rs1, imm }),
                0b010 => Ok(Instruction::Slti { rd, rs1, imm }),
                0b011 => Ok(Instruction::Sltiu { rd, rs1, imm }),
                0b100 => Ok(Instruction::Xori { rd, rs1, imm }),
                0b110 => Ok(Instruction::Ori { rd, rs1, imm }),
                0b111 => Ok(Instruction::Andi { rd, rs1, imm }),
                0b001 => {
                    let f7 = funct7(word);
                    if f7 != 0x00 {
                        return Err(DecodeError::InvalidFunct7 {
                            opcode: op,
                            funct3: f3,
                            funct7: f7,
                        });
                    }
                    let shamt = (word >> 20) & 0x1f;
                    Ok(Instruction::Slli { rd, rs1, shamt })
                }
                0b101 => {
                    let f7 = funct7(word);
                    let shamt = (word >> 20) & 0x1f;
                    match f7 {
                        0x00 => Ok(Instruction::Srli { rd, rs1, shamt }),
                        0x20 => Ok(Instruction::Srai { rd, rs1, shamt }),
                        _ => Err(DecodeError::InvalidFunct7 {
                            opcode: op,
                            funct3: f3,
                            funct7: f7,
                        }),
                    }
                }
                _ => Err(DecodeError::InvalidFunct3 {
                    opcode: op,
                    funct3: f3,
                }),
            }
        }

        // OP: R-type (RV32I + RV32M)
        0x33 => {
            let f3 = funct3(word);
            let f7 = funct7(word);
            let rd = rd(word);
            let rs1 = rs1(word);
            let rs2 = rs2(word);

            match f7 {
                0x00 => match f3 {
                    0b000 => Ok(Instruction::Add { rd, rs1, rs2 }),
                    0b001 => Ok(Instruction::Sll { rd, rs1, rs2 }),
                    0b010 => Ok(Instruction::Slt { rd, rs1, rs2 }),
                    0b011 => Ok(Instruction::Sltu { rd, rs1, rs2 }),
                    0b100 => Ok(Instruction::Xor { rd, rs1, rs2 }),
                    0b101 => Ok(Instruction::Srl { rd, rs1, rs2 }),
                    0b110 => Ok(Instruction::Or { rd, rs1, rs2 }),
                    0b111 => Ok(Instruction::And { rd, rs1, rs2 }),
                    _ => Err(DecodeError::InvalidFunct3 {
                        opcode: op,
                        funct3: f3,
                    }),
                },
                0x20 => match f3 {
                    0b000 => Ok(Instruction::Sub { rd, rs1, rs2 }),
                    0b101 => Ok(Instruction::Sra { rd, rs1, rs2 }),
                    _ => Err(DecodeError::InvalidFunct3 {
                        opcode: op,
                        funct3: f3,
                    }),
                },
                0x01 => match f3 {
                    0b000 => Ok(Instruction::Mul { rd, rs1, rs2 }),
                    0b001 => Ok(Instruction::Mulh { rd, rs1, rs2 }),
                    0b010 => Ok(Instruction::Mulhsu { rd, rs1, rs2 }),
                    0b011 => Ok(Instruction::Mulhu { rd, rs1, rs2 }),
                    0b100 => Ok(Instruction::Div { rd, rs1, rs2 }),
                    0b101 => Ok(Instruction::Divu { rd, rs1, rs2 }),
                    0b110 => Ok(Instruction::Rem { rd, rs1, rs2 }),
                    0b111 => Ok(Instruction::Remu { rd, rs1, rs2 }),
                    _ => Err(DecodeError::InvalidFunct3 {
                        opcode: op,
                        funct3: f3,
                    }),
                },
                _ => Err(DecodeError::InvalidFunct7 {
                    opcode: op,
                    funct3: f3,
                    funct7: f7,
                }),
            }
        }

        // SYSTEM
        0x73 => {
            let f3 = funct3(word);
            if f3 == 0b000 {
                let imm12 = (word >> 20) & 0xfff;
                match imm12 {
                    0x000 => Ok(Instruction::Ecall),
                    0x001 => Ok(Instruction::Ebreak),
                    _ => Err(DecodeError::UnknownOpcode(word)),
                }
            } else {
                Err(DecodeError::InvalidFunct3 {
                    opcode: op,
                    funct3: f3,
                })
            }
        }

        // MISC-MEM (FENCE)
        0x0f => {
            let f3 = funct3(word);
            match f3 {
                0b000 => {
                    let pred = ((word >> 24) & 0xf) as u8;
                    let succ = ((word >> 20) & 0xf) as u8;
                    Ok(Instruction::Fence { pred, succ })
                }
                0b001 => Ok(Instruction::FenceI),
                _ => Err(DecodeError::InvalidFunct3 {
                    opcode: op,
                    funct3: f3,
                }),
            }
        }

        _ => Err(DecodeError::UnknownOpcode(op)),
    }
}
