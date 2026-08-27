//! CPU State and Register File for RV32IM.

use rv_isa::Register;
use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct CpuState {
    registers: [u32; 32],
    pub pc: u32,
}

impl Default for CpuState {
    fn default() -> Self {
        Self::new(0)
    }
}

impl CpuState {
    pub fn new(entry_pc: u32) -> Self {
        Self {
            registers: [0; 32],
            pc: entry_pc,
        }
    }

    #[inline(always)]
    pub fn read_reg(&self, reg: Register) -> u32 {
        if reg == Register::ZERO {
            0
        } else {
            self.registers[reg.num() as usize]
        }
    }

    #[inline(always)]
    pub fn write_reg(&mut self, reg: Register, val: u32) {
        if reg != Register::ZERO {
            self.registers[reg.num() as usize] = val;
        }
    }

    pub fn registers(&self) -> &[u32; 32] {
        &self.registers
    }

    pub fn reset(&mut self, entry_pc: u32) {
        self.registers = [0; 32];
        self.pc = entry_pc;
    }
}

impl fmt::Debug for CpuState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "CPU State (PC = 0x{:08x}):", self.pc)?;
        for i in 0..32 {
            let reg = Register::new(i as u8).unwrap();
            write!(
                f,
                "{:>4} (x{:02}): 0x{:08x}  ",
                reg.abi_name(),
                i,
                self.registers[i]
            )?;
            if (i + 1) % 4 == 0 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}
