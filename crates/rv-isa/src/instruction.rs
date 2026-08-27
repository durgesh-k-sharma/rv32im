//! RV32IM Instruction set definition.

use crate::Register;
use std::fmt;

/// All instructions supported by RV32IM (Unprivileged Base Integer + M Extension).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Instruction {
    // --- RV32I Base Integer ---
    // R-type Arithmetic / Logic
    Add {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Sub {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Sll {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Slt {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Sltu {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Xor {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Srl {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Sra {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Or {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    And {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },

    // I-type Arithmetic / Logic
    Addi {
        rd: Register,
        rs1: Register,
        imm: i32,
    },
    Slti {
        rd: Register,
        rs1: Register,
        imm: i32,
    },
    Sltiu {
        rd: Register,
        rs1: Register,
        imm: i32,
    },
    Xori {
        rd: Register,
        rs1: Register,
        imm: i32,
    },
    Ori {
        rd: Register,
        rs1: Register,
        imm: i32,
    },
    Andi {
        rd: Register,
        rs1: Register,
        imm: i32,
    },
    Slli {
        rd: Register,
        rs1: Register,
        shamt: u32,
    },
    Srli {
        rd: Register,
        rs1: Register,
        shamt: u32,
    },
    Srai {
        rd: Register,
        rs1: Register,
        shamt: u32,
    },

    // Upper Immediate (U-type)
    Lui {
        rd: Register,
        imm: i32,
    },
    Auipc {
        rd: Register,
        imm: i32,
    },

    // Jumps
    Jal {
        rd: Register,
        offset: i32,
    },
    Jalr {
        rd: Register,
        rs1: Register,
        offset: i32,
    },

    // Branches (B-type)
    Beq {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },
    Bne {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },
    Blt {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },
    Bge {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },
    Bltu {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },
    Bgeu {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },

    // Loads (I-type)
    Lb {
        rd: Register,
        rs1: Register,
        offset: i32,
    },
    Lh {
        rd: Register,
        rs1: Register,
        offset: i32,
    },
    Lw {
        rd: Register,
        rs1: Register,
        offset: i32,
    },
    Lbu {
        rd: Register,
        rs1: Register,
        offset: i32,
    },
    Lhu {
        rd: Register,
        rs1: Register,
        offset: i32,
    },

    // Stores (S-type)
    Sb {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },
    Sh {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },
    Sw {
        rs1: Register,
        rs2: Register,
        offset: i32,
    },

    // System / Misc
    Ecall,
    Ebreak,
    Fence {
        pred: u8,
        succ: u8,
    },
    FenceI,

    // --- RV32M Extension ---
    Mul {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Mulh {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Mulhsu {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Mulhu {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Div {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Divu {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Rem {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
    Remu {
        rd: Register,
        rs1: Register,
        rs2: Register,
    },
}

impl Instruction {
    /// Returns the mnemonic name of the instruction.
    pub const fn mnemonic(&self) -> &'static str {
        match self {
            Instruction::Add { .. } => "add",
            Instruction::Sub { .. } => "sub",
            Instruction::Sll { .. } => "sll",
            Instruction::Slt { .. } => "slt",
            Instruction::Sltu { .. } => "sltu",
            Instruction::Xor { .. } => "xor",
            Instruction::Srl { .. } => "srl",
            Instruction::Sra { .. } => "sra",
            Instruction::Or { .. } => "or",
            Instruction::And { .. } => "and",
            Instruction::Addi { .. } => "addi",
            Instruction::Slti { .. } => "slti",
            Instruction::Sltiu { .. } => "sltiu",
            Instruction::Xori { .. } => "xori",
            Instruction::Ori { .. } => "ori",
            Instruction::Andi { .. } => "andi",
            Instruction::Slli { .. } => "slli",
            Instruction::Srli { .. } => "srli",
            Instruction::Srai { .. } => "srai",
            Instruction::Lui { .. } => "lui",
            Instruction::Auipc { .. } => "auipc",
            Instruction::Jal { .. } => "jal",
            Instruction::Jalr { .. } => "jalr",
            Instruction::Beq { .. } => "beq",
            Instruction::Bne { .. } => "bne",
            Instruction::Blt { .. } => "blt",
            Instruction::Bge { .. } => "bge",
            Instruction::Bltu { .. } => "bltu",
            Instruction::Bgeu { .. } => "bgeu",
            Instruction::Lb { .. } => "lb",
            Instruction::Lh { .. } => "lh",
            Instruction::Lw { .. } => "lw",
            Instruction::Lbu { .. } => "lbu",
            Instruction::Lhu { .. } => "lhu",
            Instruction::Sb { .. } => "sb",
            Instruction::Sh { .. } => "sh",
            Instruction::Sw { .. } => "sw",
            Instruction::Ecall => "ecall",
            Instruction::Ebreak => "ebreak",
            Instruction::Fence { .. } => "fence",
            Instruction::FenceI => "fence.i",
            Instruction::Mul { .. } => "mul",
            Instruction::Mulh { .. } => "mulh",
            Instruction::Mulhsu { .. } => "mulhsu",
            Instruction::Mulhu { .. } => "mulhu",
            Instruction::Div { .. } => "div",
            Instruction::Divu { .. } => "divu",
            Instruction::Rem { .. } => "rem",
            Instruction::Remu { .. } => "remu",
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::Add { rd, rs1, rs2 }
            | Instruction::Sub { rd, rs1, rs2 }
            | Instruction::Sll { rd, rs1, rs2 }
            | Instruction::Slt { rd, rs1, rs2 }
            | Instruction::Sltu { rd, rs1, rs2 }
            | Instruction::Xor { rd, rs1, rs2 }
            | Instruction::Srl { rd, rs1, rs2 }
            | Instruction::Sra { rd, rs1, rs2 }
            | Instruction::Or { rd, rs1, rs2 }
            | Instruction::And { rd, rs1, rs2 }
            | Instruction::Mul { rd, rs1, rs2 }
            | Instruction::Mulh { rd, rs1, rs2 }
            | Instruction::Mulhsu { rd, rs1, rs2 }
            | Instruction::Mulhu { rd, rs1, rs2 }
            | Instruction::Div { rd, rs1, rs2 }
            | Instruction::Divu { rd, rs1, rs2 }
            | Instruction::Rem { rd, rs1, rs2 }
            | Instruction::Remu { rd, rs1, rs2 } => {
                write!(f, "{:<7} {}, {}, {}", self.mnemonic(), rd, rs1, rs2)
            }

            Instruction::Addi { rd, rs1, imm }
            | Instruction::Slti { rd, rs1, imm }
            | Instruction::Sltiu { rd, rs1, imm }
            | Instruction::Xori { rd, rs1, imm }
            | Instruction::Ori { rd, rs1, imm }
            | Instruction::Andi { rd, rs1, imm } => {
                write!(f, "{:<7} {}, {}, {}", self.mnemonic(), rd, rs1, imm)
            }

            Instruction::Slli { rd, rs1, shamt }
            | Instruction::Srli { rd, rs1, shamt }
            | Instruction::Srai { rd, rs1, shamt } => {
                write!(f, "{:<7} {}, {}, {}", self.mnemonic(), rd, rs1, shamt)
            }

            Instruction::Lui { rd, imm } | Instruction::Auipc { rd, imm } => {
                write!(
                    f,
                    "{:<7} {}, 0x{:x}",
                    self.mnemonic(),
                    rd,
                    ((imm >> 12) as u32) & 0xf_ffff
                )
            }

            Instruction::Jal { rd, offset } => {
                write!(f, "{:<7} {}, {}", self.mnemonic(), rd, offset)
            }

            Instruction::Jalr { rd, rs1, offset } => {
                if *offset == 0 {
                    write!(f, "{:<7} {}, ({})", self.mnemonic(), rd, rs1)
                } else {
                    write!(f, "{:<7} {}, {}({})", self.mnemonic(), rd, offset, rs1)
                }
            }

            Instruction::Beq { rs1, rs2, offset }
            | Instruction::Bne { rs1, rs2, offset }
            | Instruction::Blt { rs1, rs2, offset }
            | Instruction::Bge { rs1, rs2, offset }
            | Instruction::Bltu { rs1, rs2, offset }
            | Instruction::Bgeu { rs1, rs2, offset } => {
                write!(f, "{:<7} {}, {}, {}", self.mnemonic(), rs1, rs2, offset)
            }

            Instruction::Lb { rd, rs1, offset }
            | Instruction::Lh { rd, rs1, offset }
            | Instruction::Lw { rd, rs1, offset }
            | Instruction::Lbu { rd, rs1, offset }
            | Instruction::Lhu { rd, rs1, offset } => {
                write!(f, "{:<7} {}, {}({})", self.mnemonic(), rd, offset, rs1)
            }

            Instruction::Sb { rs1, rs2, offset }
            | Instruction::Sh { rs1, rs2, offset }
            | Instruction::Sw { rs1, rs2, offset } => {
                write!(f, "{:<7} {}, {}({})", self.mnemonic(), rs2, offset, rs1)
            }

            Instruction::Ecall => write!(f, "ecall"),
            Instruction::Ebreak => write!(f, "ebreak"),
            Instruction::Fence { pred, succ } => write!(f, "fence {:x}, {:x}", pred, succ),
            Instruction::FenceI => write!(f, "fence.i"),
        }
    }
}
