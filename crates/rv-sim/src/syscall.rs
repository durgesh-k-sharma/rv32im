//! Syscall handling and pluggable I/O for the RV32IM Simulator.

use crate::cpu::CpuState;
use crate::error::SimError;
use crate::memory::Memory;
use rv_isa::Register;
use std::io::{self, BufRead, Write};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyscallOutcome {
    Continue,
    Exit(i32),
}

pub trait SyscallHandler {
    fn handle_syscall(
        &mut self,
        cpu: &mut CpuState,
        memory: &mut Memory,
    ) -> Result<SyscallOutcome, SimError>;
}

/// Default standard I/O syscall handler using `std::io::stdin` and `std::io::stdout`.
pub struct DefaultSyscallHandler;

impl SyscallHandler for DefaultSyscallHandler {
    fn handle_syscall(
        &mut self,
        cpu: &mut CpuState,
        memory: &mut Memory,
    ) -> Result<SyscallOutcome, SimError> {
        let syscall_num = cpu.read_reg(Register::A7);
        let a0 = cpu.read_reg(Register::A0);

        match syscall_num {
            // print_int
            1 => {
                print!("{}", a0 as i32);
                let _ = io::stdout().flush();
                Ok(SyscallOutcome::Continue)
            }
            // print_string
            4 => {
                let s = memory.read_null_terminated_string(a0, 1024 * 1024)?;
                print!("{}", s);
                let _ = io::stdout().flush();
                Ok(SyscallOutcome::Continue)
            }
            // read_int
            5 => {
                let mut line = String::new();
                let stdin = io::stdin();
                stdin.lock().read_line(&mut line).map_err(|e| {
                    SimError::ElfLoadError(format!("failed to read from stdin: {}", e))
                })?;
                let val: i32 = line.trim().parse().unwrap_or(0);
                cpu.write_reg(Register::A0, val as u32);
                Ok(SyscallOutcome::Continue)
            }
            // exit
            93 | 10 | 17 => Ok(SyscallOutcome::Exit(a0 as i32)),
            _ => {
                // Unknown syscall, ignore or continue
                Ok(SyscallOutcome::Continue)
            }
        }
    }
}

/// In-memory mock syscall handler capturing stdout and feeding mock stdin.
#[derive(Default, Clone, Debug)]
pub struct MockSyscallHandler {
    pub stdout_buffer: Vec<u8>,
    pub stdin_inputs: Vec<String>,
    pub stdin_cursor: usize,
}

impl MockSyscallHandler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_stdin(inputs: Vec<String>) -> Self {
        Self {
            stdout_buffer: Vec::new(),
            stdin_inputs: inputs,
            stdin_cursor: 0,
        }
    }

    pub fn stdout_as_string(&self) -> String {
        String::from_utf8_lossy(&self.stdout_buffer).to_string()
    }
}

impl SyscallHandler for MockSyscallHandler {
    fn handle_syscall(
        &mut self,
        cpu: &mut CpuState,
        memory: &mut Memory,
    ) -> Result<SyscallOutcome, SimError> {
        let syscall_num = cpu.read_reg(Register::A7);
        let a0 = cpu.read_reg(Register::A0);

        match syscall_num {
            1 => {
                let msg = format!("{}", a0 as i32);
                self.stdout_buffer.extend_from_slice(msg.as_bytes());
                Ok(SyscallOutcome::Continue)
            }
            4 => {
                let s = memory.read_null_terminated_string(a0, 1024 * 1024)?;
                self.stdout_buffer.extend_from_slice(s.as_bytes());
                Ok(SyscallOutcome::Continue)
            }
            5 => {
                let val = if self.stdin_cursor < self.stdin_inputs.len() {
                    let s = &self.stdin_inputs[self.stdin_cursor];
                    self.stdin_cursor += 1;
                    s.trim().parse::<i32>().unwrap_or(0)
                } else {
                    0
                };
                cpu.write_reg(Register::A0, val as u32);
                Ok(SyscallOutcome::Continue)
            }
            93 | 10 | 17 => Ok(SyscallOutcome::Exit(a0 as i32)),
            _ => Ok(SyscallOutcome::Continue),
        }
    }
}
