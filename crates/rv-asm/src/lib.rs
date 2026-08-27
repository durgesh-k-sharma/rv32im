//! RV32IM Assembler and ELF32 generator.

#![deny(unsafe_code)]

pub mod assembler;
pub mod ast;
pub mod diagnostic;
pub mod elf;
pub mod parser;
pub mod pseudo;
pub mod span;
pub mod symbol;
pub mod token;

pub use assembler::{Assembler, AssemblerConfig};
pub use diagnostic::{AsmDiagnostic, DiagnosticLevel, DiagnosticReporter};
pub use elf::ElfBuilder;
pub use span::Span;
pub use symbol::{SectionKind, Symbol, SymbolTable};

/// High-level function to assemble RISC-V assembly source into an ELF32 executable.
pub fn assemble(source: &str) -> Result<Vec<u8>, String> {
    let mut assembler = Assembler::new(AssemblerConfig::default());
    assembler.assemble("input.s", source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use object::{Object, ObjectSection, ObjectSymbol};

    #[test]
    fn test_basic_assembly() {
        let src = r#"
            .text
            .globl _start
        _start:
            addi a0, zero, 42
            addi a7, zero, 93
            ecall
        "#;

        let elf_bytes = assemble(src).expect("Assembly failed");
        assert!(!elf_bytes.is_empty());

        let obj = object::File::parse(&*elf_bytes).expect("Failed to parse emitted ELF");
        assert_eq!(obj.entry(), 0x0040_0000);

        let sym = obj
            .symbols()
            .find(|s| s.name() == Ok("_start"))
            .expect("Symbol _start not found");
        assert_eq!(sym.address(), 0x0040_0000);
    }

    #[test]
    fn test_pseudo_instructions() {
        let src = r#"
            .text
            .globl main
        main:
            nop
            mv a0, a1
            not a2, a3
            neg a4, a5
            seqz t0, t1
            snez t2, t3
            sltz t4, t5
            sgtz t6, s0
            beqz s1, target
            bnez s2, target
            blez s3, target
            bgez s4, target
            bltz s5, target
            bgtz s6, target
            j target
            jr ra
            ret
        target:
            li a0, 10
            li a1, 0x12345678
            la a2, target
        "#;

        let elf_bytes = assemble(src).expect("Assembly failed");
        let obj = object::File::parse(&*elf_bytes).expect("Failed to parse emitted ELF");
        let text_sec = obj.section_by_name(".text").expect("No .text section");
        assert!(text_sec.size() > 0);
    }

    #[test]
    fn test_directives_and_data() {
        let src = r#"
            .data
            .align 2
        msg:
            .asciz "Hello"
        values:
            .word 10, 20, 30
            .byte 1, 2, 3, 4
            .half 0x1234, 0x5678
            .zero 16

            .bss
            .zero 64

            .text
            .globl _start
        _start:
            la a0, msg
            lw a1, 0(a0)
            ret
        "#;

        let elf_bytes = assemble(src).expect("Assembly failed");
        let obj = object::File::parse(&*elf_bytes).expect("Failed to parse emitted ELF");

        let data_sec = obj.section_by_name(".data").expect("No .data section");
        let data = data_sec.data().unwrap();
        // Check "Hello\0"
        assert_eq!(&data[0..6], b"Hello\0");

        let bss_sec = obj.section_by_name(".bss").expect("No .bss section");
        assert_eq!(bss_sec.size(), 64);
    }

    #[test]
    fn test_constant_definition() {
        let src = r#"
            .equ CONST_A, 42
            .set CONST_B, 100
            MY_CONST = 200

            .text
        _start:
            addi a0, zero, CONST_A
            addi a1, zero, CONST_B
            addi a2, zero, MY_CONST
        "#;

        let elf_bytes = assemble(src).expect("Assembly failed");
        assert!(!elf_bytes.is_empty());
    }

    #[test]
    fn test_diagnostic_undefined_symbol() {
        let src = r#"
            .text
        _start:
            jal ra, non_existent_label
        "#;

        let res = assemble(src);
        assert!(res.is_err());
        let err_msg = res.unwrap_err();
        assert!(err_msg.contains("undefined symbol"));
        assert!(err_msg.contains("non_existent_label"));
    }

    #[test]
    fn test_diagnostic_branch_out_of_range() {
        let mut src = String::from(".text\n_start:\n");
        src.push_str("beq a0, a1, far_label\n");
        for _ in 0..2000 {
            src.push_str("nop\n");
        }
        src.push_str("far_label:\nret\n");

        let res = assemble(&src);
        assert!(res.is_err());
        let err_msg = res.unwrap_err();
        assert!(err_msg.contains("branch offset"));
        assert!(err_msg.contains("out of range"));
    }
}
