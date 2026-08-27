//! Error types for RV32IM ISA encoding and decoding.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DecodeError {
    #[error("unknown opcode: 0x{0:02x}")]
    UnknownOpcode(u32),

    #[error("invalid funct3 0x{funct3:x} for opcode 0x{opcode:02x}")]
    InvalidFunct3 { opcode: u32, funct3: u32 },

    #[error("invalid funct7 0x{funct7:02x} for opcode 0x{opcode:02x}, funct3 0x{funct3:x}")]
    InvalidFunct7 {
        opcode: u32,
        funct3: u32,
        funct7: u32,
    },

    #[error("invalid shift amount: {0}")]
    InvalidShiftAmount(u32),

    #[error("invalid register index: {0}")]
    InvalidRegister(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RegisterParseError {
    #[error("unknown register name: '{0}'")]
    UnknownRegister(String),

    #[error("register number out of range: x{0} (must be x0-x31)")]
    OutOfRange(u32),
}
