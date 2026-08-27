//! RV32IM Instruction Set Simulator Engine.

use crate::cpu::CpuState;
use crate::error::SimError;
use crate::memory::Memory;
use crate::syscall::{DefaultSyscallHandler, SyscallHandler, SyscallOutcome};
use rv_isa::{decode, Instruction, Register};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepOutcome {
    Continue,
    Breakpoint(u32),
    Ebreak,
    Halted { exit_code: i32 },
}

pub struct Simulator<S: SyscallHandler = DefaultSyscallHandler> {
    pub cpu: CpuState,
    pub memory: Memory,
    pub syscall_handler: S,
    pub breakpoints: HashSet<u32>,
    pub symbols: HashMap<String, u32>,
    pub tohost_addr: Option<u32>,
    pub conformance_mode: bool,
    pub instruction_count: u64,
}

impl Simulator<DefaultSyscallHandler> {
    pub fn new(memory: Memory) -> Self {
        Self::with_syscall_handler(memory, DefaultSyscallHandler)
    }
}

impl<S: SyscallHandler> Simulator<S> {
    pub fn with_syscall_handler(memory: Memory, syscall_handler: S) -> Self {
        Self {
            cpu: CpuState::new(0),
            memory,
            syscall_handler,
            breakpoints: HashSet::new(),
            symbols: HashMap::new(),
            tohost_addr: None,
            conformance_mode: false,
            instruction_count: 0,
        }
    }

    pub fn set_entry_point(&mut self, entry_pc: u32) {
        self.cpu.pc = entry_pc;
    }

    pub fn add_breakpoint(&mut self, addr: u32) {
        self.breakpoints.insert(addr);
    }

    pub fn remove_breakpoint(&mut self, addr: u32) -> bool {
        self.breakpoints.remove(&addr)
    }

    pub fn clear_breakpoints(&mut self) {
        self.breakpoints.clear();
    }

    pub fn step(&mut self) -> Result<StepOutcome, SimError> {
        let pc = self.cpu.pc;

        // Misaligned instruction fetch
        if !pc.is_multiple_of(4) {
            return Err(SimError::MisalignedInstructionFetch(pc));
        }

        // Fetch
        let word = self.memory.read_u32(pc)?;

        // Decode
        let inst = decode(word).map_err(|_| SimError::IllegalInstruction { word, pc })?;

        let mut next_pc = pc.wrapping_add(4);
        let mut write_back: Option<(Register, u32)> = None;

        // Execute
        match inst {
            // R-type Arithmetic / Logic
            Instruction::Add { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, v1.wrapping_add(v2)));
            }
            Instruction::Sub { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, v1.wrapping_sub(v2)));
            }
            Instruction::Sll { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, v1.wrapping_shl(v2 & 0x1f)));
            }
            Instruction::Slt { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1) as i32;
                let v2 = self.cpu.read_reg(rs2) as i32;
                write_back = Some((rd, if v1 < v2 { 1 } else { 0 }));
            }
            Instruction::Sltu { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, if v1 < v2 { 1 } else { 0 }));
            }
            Instruction::Xor { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, v1 ^ v2));
            }
            Instruction::Srl { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, v1.wrapping_shr(v2 & 0x1f)));
            }
            Instruction::Sra { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1) as i32;
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, (v1.wrapping_shr(v2 & 0x1f)) as u32));
            }
            Instruction::Or { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, v1 | v2));
            }
            Instruction::And { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                write_back = Some((rd, v1 & v2));
            }

            // I-type Arithmetic / Logic
            Instruction::Addi { rd, rs1, imm } => {
                let v1 = self.cpu.read_reg(rs1);
                write_back = Some((rd, v1.wrapping_add(imm as u32)));
            }
            Instruction::Slti { rd, rs1, imm } => {
                let v1 = self.cpu.read_reg(rs1) as i32;
                write_back = Some((rd, if v1 < imm { 1 } else { 0 }));
            }
            Instruction::Sltiu { rd, rs1, imm } => {
                let v1 = self.cpu.read_reg(rs1);
                write_back = Some((rd, if v1 < (imm as u32) { 1 } else { 0 }));
            }
            Instruction::Xori { rd, rs1, imm } => {
                let v1 = self.cpu.read_reg(rs1);
                write_back = Some((rd, v1 ^ (imm as u32)));
            }
            Instruction::Ori { rd, rs1, imm } => {
                let v1 = self.cpu.read_reg(rs1);
                write_back = Some((rd, v1 | (imm as u32)));
            }
            Instruction::Andi { rd, rs1, imm } => {
                let v1 = self.cpu.read_reg(rs1);
                write_back = Some((rd, v1 & (imm as u32)));
            }
            Instruction::Slli { rd, rs1, shamt } => {
                let v1 = self.cpu.read_reg(rs1);
                write_back = Some((rd, v1.wrapping_shl(shamt & 0x1f)));
            }
            Instruction::Srli { rd, rs1, shamt } => {
                let v1 = self.cpu.read_reg(rs1);
                write_back = Some((rd, v1.wrapping_shr(shamt & 0x1f)));
            }
            Instruction::Srai { rd, rs1, shamt } => {
                let v1 = self.cpu.read_reg(rs1) as i32;
                write_back = Some((rd, (v1.wrapping_shr(shamt & 0x1f)) as u32));
            }

            // Upper Immediate
            Instruction::Lui { rd, imm } => {
                write_back = Some((rd, imm as u32));
            }
            Instruction::Auipc { rd, imm } => {
                write_back = Some((rd, pc.wrapping_add(imm as u32)));
            }

            // Jumps
            Instruction::Jal { rd, offset } => {
                let target = pc.wrapping_add(offset as u32);
                if !target.is_multiple_of(4) {
                    return Err(SimError::MisalignedBranchOrJump { pc, target });
                }
                write_back = Some((rd, pc.wrapping_add(4)));
                next_pc = target;
            }
            Instruction::Jalr { rd, rs1, offset } => {
                let v1 = self.cpu.read_reg(rs1);
                let target = (v1.wrapping_add(offset as u32)) & !1;
                if !target.is_multiple_of(4) {
                    return Err(SimError::MisalignedBranchOrJump { pc, target });
                }
                write_back = Some((rd, pc.wrapping_add(4)));
                next_pc = target;
            }

            // Branches
            Instruction::Beq { rs1, rs2, offset } => {
                if self.cpu.read_reg(rs1) == self.cpu.read_reg(rs2) {
                    let target = pc.wrapping_add(offset as u32);
                    if !target.is_multiple_of(4) {
                        return Err(SimError::MisalignedBranchOrJump { pc, target });
                    }
                    next_pc = target;
                }
            }
            Instruction::Bne { rs1, rs2, offset } => {
                if self.cpu.read_reg(rs1) != self.cpu.read_reg(rs2) {
                    let target = pc.wrapping_add(offset as u32);
                    if !target.is_multiple_of(4) {
                        return Err(SimError::MisalignedBranchOrJump { pc, target });
                    }
                    next_pc = target;
                }
            }
            Instruction::Blt { rs1, rs2, offset } => {
                let v1 = self.cpu.read_reg(rs1) as i32;
                let v2 = self.cpu.read_reg(rs2) as i32;
                if v1 < v2 {
                    let target = pc.wrapping_add(offset as u32);
                    if !target.is_multiple_of(4) {
                        return Err(SimError::MisalignedBranchOrJump { pc, target });
                    }
                    next_pc = target;
                }
            }
            Instruction::Bge { rs1, rs2, offset } => {
                let v1 = self.cpu.read_reg(rs1) as i32;
                let v2 = self.cpu.read_reg(rs2) as i32;
                if v1 >= v2 {
                    let target = pc.wrapping_add(offset as u32);
                    if !target.is_multiple_of(4) {
                        return Err(SimError::MisalignedBranchOrJump { pc, target });
                    }
                    next_pc = target;
                }
            }
            Instruction::Bltu { rs1, rs2, offset } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                if v1 < v2 {
                    let target = pc.wrapping_add(offset as u32);
                    if !target.is_multiple_of(4) {
                        return Err(SimError::MisalignedBranchOrJump { pc, target });
                    }
                    next_pc = target;
                }
            }
            Instruction::Bgeu { rs1, rs2, offset } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                if v1 >= v2 {
                    let target = pc.wrapping_add(offset as u32);
                    if !target.is_multiple_of(4) {
                        return Err(SimError::MisalignedBranchOrJump { pc, target });
                    }
                    next_pc = target;
                }
            }

            // Loads
            Instruction::Lb { rd, rs1, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = (self.memory.read_i8(addr)? as i32) as u32;
                write_back = Some((rd, val));
            }
            Instruction::Lh { rd, rs1, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = (self.memory.read_i16(addr)? as i32) as u32;
                write_back = Some((rd, val));
            }
            Instruction::Lw { rd, rs1, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = self.memory.read_u32(addr)?;
                write_back = Some((rd, val));
            }
            Instruction::Lbu { rd, rs1, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = self.memory.read_u8(addr)? as u32;
                write_back = Some((rd, val));
            }
            Instruction::Lhu { rd, rs1, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = self.memory.read_u16(addr)? as u32;
                write_back = Some((rd, val));
            }

            // Stores
            Instruction::Sb { rs1, rs2, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = self.cpu.read_reg(rs2) as u8;
                self.memory.write_u8(addr, val)?;
                if self.check_tohost(addr, val as u32)? {
                    return Ok(StepOutcome::Halted { exit_code: 0 });
                }
            }
            Instruction::Sh { rs1, rs2, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = self.cpu.read_reg(rs2) as u16;
                self.memory.write_u16(addr, val)?;
                if self.check_tohost(addr, val as u32)? {
                    return Ok(StepOutcome::Halted { exit_code: 0 });
                }
            }
            Instruction::Sw { rs1, rs2, offset } => {
                let addr = self.cpu.read_reg(rs1).wrapping_add(offset as u32);
                let val = self.cpu.read_reg(rs2);
                self.memory.write_u32(addr, val)?;
                if self.check_tohost(addr, val)? {
                    return Ok(StepOutcome::Halted { exit_code: 0 });
                }
            }

            // System
            Instruction::Ecall => {
                let outcome = self
                    .syscall_handler
                    .handle_syscall(&mut self.cpu, &mut self.memory)?;
                match outcome {
                    SyscallOutcome::Continue => {}
                    SyscallOutcome::Exit(code) => {
                        self.cpu.pc = next_pc;
                        self.instruction_count += 1;
                        return Ok(StepOutcome::Halted { exit_code: code });
                    }
                }
            }
            Instruction::Ebreak => {
                self.cpu.pc = next_pc;
                self.instruction_count += 1;
                return Ok(StepOutcome::Ebreak);
            }
            Instruction::Fence { .. } | Instruction::FenceI => {}

            // RV32M Extension
            Instruction::Mul { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1) as u64;
                let v2 = self.cpu.read_reg(rs2) as u64;
                write_back = Some((rd, v1.wrapping_mul(v2) as u32));
            }
            Instruction::Mulh { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1) as i32 as i64;
                let v2 = self.cpu.read_reg(rs2) as i32 as i64;
                write_back = Some((rd, (v1.wrapping_mul(v2) >> 32) as u32));
            }
            Instruction::Mulhsu { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1) as i32 as i64;
                let v2 = self.cpu.read_reg(rs2) as u64 as i64;
                write_back = Some((rd, (v1.wrapping_mul(v2) >> 32) as u32));
            }
            Instruction::Mulhu { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1) as u64;
                let v2 = self.cpu.read_reg(rs2) as u64;
                write_back = Some((rd, (v1.wrapping_mul(v2) >> 32) as u32));
            }
            Instruction::Div { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                let res = if v2 == 0 {
                    0xffff_ffff
                } else if v1 == 0x8000_0000 && v2 == 0xffff_ffff {
                    0x8000_0000
                } else {
                    ((v1 as i32) / (v2 as i32)) as u32
                };
                write_back = Some((rd, res));
            }
            Instruction::Divu { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                let res = v1.checked_div(v2).unwrap_or(0xffff_ffff);
                write_back = Some((rd, res));
            }
            Instruction::Rem { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                let res = if v2 == 0 {
                    v1
                } else if v1 == 0x8000_0000 && v2 == 0xffff_ffff {
                    0
                } else {
                    ((v1 as i32) % (v2 as i32)) as u32
                };
                write_back = Some((rd, res));
            }
            Instruction::Remu { rd, rs1, rs2 } => {
                let v1 = self.cpu.read_reg(rs1);
                let v2 = self.cpu.read_reg(rs2);
                let res = v1.checked_rem(v2).unwrap_or(v1);
                write_back = Some((rd, res));
            }
        }

        // Apply write back
        if let Some((rd, val)) = write_back {
            self.cpu.write_reg(rd, val);
        }

        self.cpu.pc = next_pc;
        self.instruction_count += 1;

        if self.breakpoints.contains(&self.cpu.pc) {
            Ok(StepOutcome::Breakpoint(self.cpu.pc))
        } else {
            Ok(StepOutcome::Continue)
        }
    }

    fn check_tohost(&self, addr: u32, val: u32) -> Result<bool, SimError> {
        if self.conformance_mode {
            if let Some(tohost) = self.tohost_addr {
                if addr == tohost && val != 0 {
                    if val == 1 || (val >> 1) == 0 {
                        return Ok(true); // Test passed
                    } else {
                        let test_num = val >> 1;
                        return Err(SimError::ConformanceTestFailed {
                            test_num,
                            tohost_val: val,
                        });
                    }
                }
            }
        }
        Ok(false)
    }

    pub fn run(&mut self, max_instructions: Option<u64>) -> Result<StepOutcome, SimError> {
        let max_inst = max_instructions.unwrap_or(u64::MAX);
        let start_inst = self.instruction_count;

        loop {
            if self.instruction_count - start_inst >= max_inst {
                return Err(SimError::InstructionLimitReached(max_inst));
            }

            let outcome = self.step()?;
            match outcome {
                StepOutcome::Continue => {}
                other => return Ok(other),
            }
        }
    }
}
