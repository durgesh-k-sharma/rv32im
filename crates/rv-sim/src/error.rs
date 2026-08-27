//! Error types for the RV32IM simulator.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SimError {
    #[error("illegal instruction word 0x{word:08x} at PC 0x{pc:08x}")]
    IllegalInstruction { word: u32, pc: u32 },

    #[error("misaligned instruction fetch at PC 0x{0:08x} (must be 4-byte aligned)")]
    MisalignedInstructionFetch(u32),

    #[error("misaligned jump/branch target 0x{target:08x} at PC 0x{pc:08x}")]
    MisalignedBranchOrJump { pc: u32, target: u32 },

    #[error("memory access out of bounds: address 0x{addr:08x}, size {size} bytes")]
    MemoryOutOfBounds { addr: u32, size: usize },

    #[error("ELF loading error: {0}")]
    ElfLoadError(String),

    #[error("conformance test failed: test case #{test_num} (tohost=0x{tohost_val:x})")]
    ConformanceTestFailed { test_num: u32, tohost_val: u32 },

    #[error("execution limit reached ({0} instructions)")]
    InstructionLimitReached(u64),
}
