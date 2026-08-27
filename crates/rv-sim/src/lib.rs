//! RV32IM Instruction Set Simulator.

#![deny(unsafe_code)]

pub mod cpu;
pub mod error;
pub mod loader;
pub mod memory;
pub mod simulator;
pub mod syscall;

pub use cpu::CpuState;
pub use error::SimError;
pub use loader::{ElfLoader, LoadedElf};
pub use memory::Memory;
pub use simulator::{Simulator, StepOutcome};
pub use syscall::{DefaultSyscallHandler, MockSyscallHandler, SyscallHandler, SyscallOutcome};

#[cfg(test)]
mod tests {
    use super::*;
    use rv_isa::{encode, Instruction, Register};

    #[test]
    fn test_rv32i_arithmetic() {
        let mut sim = Simulator::new(Memory::default_16mb());
        sim.set_entry_point(0x1000);

        let prog = vec![
            Instruction::Addi {
                rd: Register::A0,
                rs1: Register::ZERO,
                imm: 10,
            },
            Instruction::Addi {
                rd: Register::A1,
                rs1: Register::ZERO,
                imm: 20,
            },
            Instruction::Add {
                rd: Register::A2,
                rs1: Register::A0,
                rs2: Register::A1,
            },
            Instruction::Sub {
                rd: Register::A3,
                rs1: Register::A2,
                rs2: Register::A0,
            },
            Instruction::Ecall,
        ];

        let mut addr = 0x1000;
        for inst in prog {
            let bytes = encode(&inst).to_le_bytes();
            sim.memory.load_bytes(addr, &bytes).unwrap();
            addr += 4;
        }

        // Run 4 steps
        for _ in 0..4 {
            assert_eq!(sim.step().unwrap(), StepOutcome::Continue);
        }

        assert_eq!(sim.cpu.read_reg(Register::A0), 10);
        assert_eq!(sim.cpu.read_reg(Register::A1), 20);
        assert_eq!(sim.cpu.read_reg(Register::A2), 30);
        assert_eq!(sim.cpu.read_reg(Register::A3), 20);
    }

    #[test]
    fn test_m_extension_div_rem_edge_cases() {
        let mut sim = Simulator::new(Memory::default_16mb());
        sim.set_entry_point(0x1000);

        let prog = vec![
            // 1. Div by zero (signed) -> -1
            Instruction::Addi {
                rd: Register::A0,
                rs1: Register::ZERO,
                imm: 42,
            },
            Instruction::Div {
                rd: Register::T0,
                rs1: Register::A0,
                rs2: Register::ZERO,
            },
            // 2. Div by zero (unsigned) -> 0xFFFFFFFF
            Instruction::Divu {
                rd: Register::T1,
                rs1: Register::A0,
                rs2: Register::ZERO,
            },
            // 3. Rem by zero (signed) -> dividend (42)
            Instruction::Rem {
                rd: Register::T2,
                rs1: Register::A0,
                rs2: Register::ZERO,
            },
            // 4. Rem by zero (unsigned) -> dividend (42)
            Instruction::Remu {
                rd: Register::T3,
                rs1: Register::A0,
                rs2: Register::ZERO,
            },
            // 5. Signed overflow: INT_MIN / -1 -> INT_MIN, Rem -> 0
            Instruction::Lui {
                rd: Register::S0,
                imm: 0x8000_0000u32 as i32,
            }, // INT_MIN
            Instruction::Addi {
                rd: Register::S1,
                rs1: Register::ZERO,
                imm: -1,
            }, // -1
            Instruction::Div {
                rd: Register::T4,
                rs1: Register::S0,
                rs2: Register::S1,
            },
            Instruction::Rem {
                rd: Register::T5,
                rs1: Register::S0,
                rs2: Register::S1,
            },
        ];

        let mut addr = 0x1000;
        for inst in &prog {
            let bytes = encode(inst).to_le_bytes();
            sim.memory.load_bytes(addr, &bytes).unwrap();
            addr += 4;
        }

        for _ in 0..prog.len() {
            assert_eq!(sim.step().unwrap(), StepOutcome::Continue);
        }

        assert_eq!(sim.cpu.read_reg(Register::T0), 0xffff_ffff); // Div by zero signed
        assert_eq!(sim.cpu.read_reg(Register::T1), 0xffff_ffff); // Div by zero unsigned
        assert_eq!(sim.cpu.read_reg(Register::T2), 42); // Rem by zero signed
        assert_eq!(sim.cpu.read_reg(Register::T3), 42); // Rem by zero unsigned
        assert_eq!(sim.cpu.read_reg(Register::T4), 0x8000_0000); // INT_MIN / -1
        assert_eq!(sim.cpu.read_reg(Register::T5), 0); // INT_MIN % -1
    }

    #[test]
    fn test_m_extension_multiplication() {
        let mut sim = Simulator::new(Memory::default_16mb());
        sim.set_entry_point(0x1000);

        let prog = vec![
            // A0 = -2, A1 = -3
            Instruction::Addi {
                rd: Register::A0,
                rs1: Register::ZERO,
                imm: -2,
            },
            Instruction::Addi {
                rd: Register::A1,
                rs1: Register::ZERO,
                imm: -3,
            },
            Instruction::Mul {
                rd: Register::T0,
                rs1: Register::A0,
                rs2: Register::A1,
            }, // 6
            Instruction::Mulh {
                rd: Register::T1,
                rs1: Register::A0,
                rs2: Register::A1,
            }, // 0
            Instruction::Mulhu {
                rd: Register::T2,
                rs1: Register::A0,
                rs2: Register::A1,
            }, // large unsigned upper
        ];

        let mut addr = 0x1000;
        for inst in &prog {
            let bytes = encode(inst).to_le_bytes();
            sim.memory.load_bytes(addr, &bytes).unwrap();
            addr += 4;
        }

        for _ in 0..prog.len() {
            assert_eq!(sim.step().unwrap(), StepOutcome::Continue);
        }

        assert_eq!(sim.cpu.read_reg(Register::T0), 6);
        assert_eq!(sim.cpu.read_reg(Register::T1), 0);
        let u_upper = ((0xffff_fffeu64 * 0xffff_fffd) >> 32) as u32;
        assert_eq!(sim.cpu.read_reg(Register::T2), u_upper);
    }

    #[test]
    fn test_syscalls_with_mock() {
        let mock_io = MockSyscallHandler::new();
        let mut sim = Simulator::with_syscall_handler(Memory::default_16mb(), mock_io);
        sim.set_entry_point(0x1000);

        // Store "Hi\0" at 0x2000
        sim.memory.load_bytes(0x2000, b"Hi\0").unwrap();

        let prog = vec![
            // print_int 123
            Instruction::Addi {
                rd: Register::A7,
                rs1: Register::ZERO,
                imm: 1,
            },
            Instruction::Addi {
                rd: Register::A0,
                rs1: Register::ZERO,
                imm: 123,
            },
            Instruction::Ecall,
            // print_string at 0x2000
            Instruction::Addi {
                rd: Register::A7,
                rs1: Register::ZERO,
                imm: 4,
            },
            Instruction::Lui {
                rd: Register::A0,
                imm: 0x2000,
            },
            Instruction::Ecall,
            // exit 0
            Instruction::Addi {
                rd: Register::A7,
                rs1: Register::ZERO,
                imm: 93,
            },
            Instruction::Addi {
                rd: Register::A0,
                rs1: Register::ZERO,
                imm: 0,
            },
            Instruction::Ecall,
        ];

        let mut addr = 0x1000;
        for inst in &prog {
            let bytes = encode(inst).to_le_bytes();
            sim.memory.load_bytes(addr, &bytes).unwrap();
            addr += 4;
        }

        let outcome = sim.run(Some(100)).unwrap();
        assert_eq!(outcome, StepOutcome::Halted { exit_code: 0 });
        assert_eq!(sim.syscall_handler.stdout_as_string(), "123Hi");
    }
}
