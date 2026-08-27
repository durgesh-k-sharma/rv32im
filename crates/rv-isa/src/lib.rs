//! RV32IM Instruction Set Architecture definitions, encoding, and decoding.
//!
//! Provides zero-unsafe, purely functional representations of RV32I + RV32M
//! instructions, registers, encodings, and decodings.

#![deny(unsafe_code)]

pub mod decode;
pub mod encode;
pub mod error;
pub mod format;
pub mod instruction;
pub mod register;

pub use decode::decode;
pub use encode::encode;
pub use error::{DecodeError, RegisterParseError};
pub use instruction::Instruction;
pub use register::Register;

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn test_register_parsing() {
        assert_eq!("zero".parse::<Register>().unwrap(), Register::ZERO);
        assert_eq!("ra".parse::<Register>().unwrap(), Register::RA);
        assert_eq!("sp".parse::<Register>().unwrap(), Register::SP);
        assert_eq!("a0".parse::<Register>().unwrap(), Register::A0);
        assert_eq!("x10".parse::<Register>().unwrap(), Register::A0);
        assert_eq!("x0".parse::<Register>().unwrap(), Register::ZERO);
        assert_eq!("x31".parse::<Register>().unwrap(), Register::T6);
        assert!("x32".parse::<Register>().is_err());
        assert!("invalid".parse::<Register>().is_err());
    }

    #[test]
    fn test_all_instruction_variants_roundtrip() {
        let r0 = Register::ZERO;
        let r1 = Register::RA;
        let r2 = Register::SP;

        let sample_instructions = vec![
            // RV32I R-type
            Instruction::Add {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Sub {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Sll {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Slt {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Sltu {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Xor {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Srl {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Sra {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Or {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::And {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            // RV32I I-type
            Instruction::Addi {
                rd: r1,
                rs1: r2,
                imm: -2048,
            },
            Instruction::Addi {
                rd: r1,
                rs1: r2,
                imm: 2047,
            },
            Instruction::Slti {
                rd: r1,
                rs1: r2,
                imm: 100,
            },
            Instruction::Sltiu {
                rd: r1,
                rs1: r2,
                imm: 200,
            },
            Instruction::Xori {
                rd: r1,
                rs1: r2,
                imm: -1,
            },
            Instruction::Ori {
                rd: r1,
                rs1: r2,
                imm: 0x55,
            },
            Instruction::Andi {
                rd: r1,
                rs1: r2,
                imm: 0x0f,
            },
            Instruction::Slli {
                rd: r1,
                rs1: r2,
                shamt: 31,
            },
            Instruction::Srli {
                rd: r1,
                rs1: r2,
                shamt: 0,
            },
            Instruction::Srai {
                rd: r1,
                rs1: r2,
                shamt: 15,
            },
            // Upper immediate
            Instruction::Lui {
                rd: r1,
                imm: 0x1234_5000,
            },
            Instruction::Auipc {
                rd: r1,
                imm: 0x7fff_f000,
            },
            // Jumps
            Instruction::Jal {
                rd: r1,
                offset: 1048574,
            },
            Instruction::Jal {
                rd: r1,
                offset: -1048576,
            },
            Instruction::Jalr {
                rd: r1,
                rs1: r2,
                offset: -2048,
            },
            Instruction::Jalr {
                rd: r1,
                rs1: r2,
                offset: 2047,
            },
            // Branches
            Instruction::Beq {
                rs1: r1,
                rs2: r2,
                offset: 4094,
            },
            Instruction::Beq {
                rs1: r1,
                rs2: r2,
                offset: -4096,
            },
            Instruction::Bne {
                rs1: r1,
                rs2: r2,
                offset: 16,
            },
            Instruction::Blt {
                rs1: r1,
                rs2: r2,
                offset: -16,
            },
            Instruction::Bge {
                rs1: r1,
                rs2: r2,
                offset: 32,
            },
            Instruction::Bltu {
                rs1: r1,
                rs2: r2,
                offset: -32,
            },
            Instruction::Bgeu {
                rs1: r1,
                rs2: r2,
                offset: 64,
            },
            // Loads
            Instruction::Lb {
                rd: r1,
                rs1: r2,
                offset: -1,
            },
            Instruction::Lh {
                rd: r1,
                rs1: r2,
                offset: 2,
            },
            Instruction::Lw {
                rd: r1,
                rs1: r2,
                offset: -4,
            },
            Instruction::Lbu {
                rd: r1,
                rs1: r2,
                offset: 10,
            },
            Instruction::Lhu {
                rd: r1,
                rs1: r2,
                offset: -20,
            },
            // Stores
            Instruction::Sb {
                rs1: r1,
                rs2: r2,
                offset: 15,
            },
            Instruction::Sh {
                rs1: r1,
                rs2: r2,
                offset: -30,
            },
            Instruction::Sw {
                rs1: r1,
                rs2: r2,
                offset: 100,
            },
            // System
            Instruction::Ecall,
            Instruction::Ebreak,
            Instruction::Fence {
                pred: 0x3,
                succ: 0x3,
            },
            Instruction::FenceI,
            // RV32M
            Instruction::Mul {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Mulh {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Mulhsu {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Mulhu {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Div {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Divu {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Rem {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
            Instruction::Remu {
                rd: r1,
                rs1: r2,
                rs2: r0,
            },
        ];

        for inst in sample_instructions {
            let enc = encode(&inst);
            let dec =
                decode(enc).unwrap_or_else(|e| panic!("Failed to decode {:?}: {:?}", inst, e));
            assert_eq!(inst, dec, "Roundtrip mismatch for {:?}", inst);
        }
    }

    fn arb_register() -> impl Strategy<Value = Register> {
        (0u8..32).prop_map(|n| Register::new(n).unwrap())
    }

    proptest! {
        #[test]
        fn prop_decode_never_panics(word in any::<u32>()) {
            let _ = decode(word);
        }

        #[test]
        fn prop_r_type_roundtrip(
            rd in arb_register(),
            rs1 in arb_register(),
            rs2 in arb_register()
        ) {
            let inst = Instruction::Add { rd, rs1, rs2 };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);

            let inst = Instruction::Sub { rd, rs1, rs2 };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);

            let inst = Instruction::Mul { rd, rs1, rs2 };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);

            let inst = Instruction::Divu { rd, rs1, rs2 };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);
        }

        #[test]
        fn prop_i_type_roundtrip(
            rd in arb_register(),
            rs1 in arb_register(),
            imm in -2048i32..=2047i32
        ) {
            let inst = Instruction::Addi { rd, rs1, imm };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);

            let inst = Instruction::Lw { rd, rs1, offset: imm };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);
        }

        #[test]
        fn prop_b_type_roundtrip(
            rs1 in arb_register(),
            rs2 in arb_register(),
            raw_offset in -2048i32..=2047i32
        ) {
            let offset = raw_offset * 2; // Must be multiple of 2
            let inst = Instruction::Beq { rs1, rs2, offset };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);
        }

        #[test]
        fn prop_j_type_roundtrip(
            rd in arb_register(),
            raw_offset in -524288i32..=524287i32
        ) {
            let offset = raw_offset * 2; // Must be multiple of 2
            let inst = Instruction::Jal { rd, offset };
            assert_eq!(decode(encode(&inst)).unwrap(), inst);
        }
    }
}
