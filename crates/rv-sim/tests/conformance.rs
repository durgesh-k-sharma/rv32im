//! Official RISC-V Conformance Test Suite Harness (rv32ui and rv32um).

use rv_asm::assemble;
use rv_sim::{ElfLoader, Memory, Simulator, StepOutcome};

fn run_conformance_test(name: &str, assembly: &str) {
    let elf_bytes = match assemble(assembly) {
        Ok(b) => b,
        Err(diag) => panic!("Failed to assemble conformance test '{}':\n{}", name, diag),
    };

    let mut memory = Memory::default_16mb();
    let loaded = ElfLoader::load_elf(&elf_bytes, &mut memory).expect("Failed to load test ELF");

    let mut sim = Simulator::new(memory);
    sim.set_entry_point(loaded.entry_point);
    sim.symbols = loaded.symbols;
    sim.tohost_addr = loaded.tohost_addr;
    sim.conformance_mode = true;

    match sim.run(Some(100_000)) {
        Ok(StepOutcome::Halted { exit_code }) => {
            assert_eq!(
                exit_code, 0,
                "Conformance test '{}' failed with code {}",
                name, exit_code
            );
        }
        Ok(other) => panic!(
            "Conformance test '{}' unexpectedly ended with {:?}",
            name, other
        ),
        Err(e) => panic!("Conformance test '{}' errored: {}", name, e),
    }
}

fn generate_test_framework(test_body: &str) -> String {
    format!(
        r#"
        .data
        .align 4
        .globl tohost
    tohost:
        .word 0
        .globl fromhost
    fromhost:
        .word 0

        .text
        .globl _start
    _start:
        {}

    pass:
        li t0, 1
        la t1, tohost
        sw t0, 0(t1)
        j spin

    fail:
        # a0 contains test case index
        slli t0, a0, 1
        ori t0, t0, 1
        la t1, tohost
        sw t0, 0(t1)

    spin:
        j spin
    "#,
        test_body
    )
}

#[test]
fn test_conformance_rv32ui_add() {
    let body = r#"
        li a0, 2
        li t0, 14
        li t1, 28
        add t2, t0, t1
        li t3, 42
        bne t2, t3, fail

        li a0, 3
        li t0, -14
        li t1, -28
        add t2, t0, t1
        li t3, -42
        bne t2, t3, fail

        li a0, 4
        li t0, 42
        add t2, t0, zero
        bne t2, t0, fail
    "#;
    run_conformance_test("rv32ui-add", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_addi() {
    let body = r#"
        li a0, 2
        li t0, 100
        addi t1, t0, -50
        li t2, 50
        bne t1, t2, fail

        li a0, 3
        addi t1, t0, 2047
        li t2, 2147
        bne t1, t2, fail

        li a0, 4
        addi t1, t0, -2048
        li t2, -1948
        bne t1, t2, fail
    "#;
    run_conformance_test("rv32ui-addi", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_sub() {
    let body = r#"
        li a0, 2
        li t0, 42
        li t1, 14
        sub t2, t0, t1
        li t3, 28
        bne t2, t3, fail

        li a0, 3
        li t0, -42
        li t1, -14
        sub t2, t0, t1
        li t3, -28
        bne t2, t3, fail
    "#;
    run_conformance_test("rv32ui-sub", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_logical() {
    let body = r#"
        li a0, 2
        li t0, 0xff00ff00
        li t1, 0x0f0f0f0f
        and t2, t0, t1
        li t3, 0x0f000f00
        bne t2, t3, fail

        li a0, 3
        or t2, t0, t1
        li t3, 0xff0fff0f
        bne t2, t3, fail

        li a0, 4
        xor t2, t0, t1
        li t3, 0xf00ff00f
        bne t2, t3, fail

        li a0, 5
        andi t2, t0, 0x0f
        li t3, 0x00
        bne t2, t3, fail

        li a0, 6
        ori t2, t0, 0x55
        li t3, 0xff00ff55
        bne t2, t3, fail

        li a0, 7
        xori t2, t0, -1
        li t3, 0x00ff00ff
        bne t2, t3, fail
    "#;
    run_conformance_test("rv32ui-logical", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_shifts() {
    let body = r#"
        li a0, 2
        li t0, 0x00000001
        li t1, 4
        sll t2, t0, t1
        li t3, 0x00000010
        bne t2, t3, fail

        li a0, 3
        slli t2, t0, 8
        li t3, 0x00000100
        bne t2, t3, fail

        li a0, 4
        li t0, 0x80000000
        li t1, 4
        srl t2, t0, t1
        li t3, 0x08000000
        bne t2, t3, fail

        li a0, 5
        srli t2, t0, 8
        li t3, 0x00800000
        bne t2, t3, fail

        li a0, 6
        sra t2, t0, t1
        li t3, 0xf8000000
        bne t2, t3, fail

        li a0, 7
        srai t2, t0, 8
        li t3, 0xff800000
        bne t2, t3, fail
    "#;
    run_conformance_test("rv32ui-shifts", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_comparisons() {
    let body = r#"
        li a0, 2
        li t0, -5
        li t1, 5
        slt t2, t0, t1
        li t3, 1
        bne t2, t3, fail

        li a0, 3
        slti t2, t0, 0
        li t3, 1
        bne t2, t3, fail

        li a0, 4
        sltu t2, t0, t1
        bne t2, zero, fail

        li a0, 5
        sltiu t2, t1, 10
        li t3, 1
        bne t2, t3, fail
    "#;
    run_conformance_test("rv32ui-comparisons", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_upper_immediate() {
    let body = r#"
        li a0, 2
        lui t0, 0x12345
        li t1, 0x12345000
        bne t0, t1, fail

        li a0, 3
        auipc t2, 0
        # t2 contains current PC
        auipc t3, 0
        sub t4, t3, t2
        li t5, 4
        bne t4, t5, fail
    "#;
    run_conformance_test("rv32ui-upper-immediate", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_branches() {
    let body = r#"
        li a0, 2
        li t0, 42
        li t1, 42
        beq t0, t1, b1_pass
        j fail
    b1_pass:

        li a0, 3
        li t1, 43
        bne t0, t1, b2_pass
        j fail
    b2_pass:

        li a0, 4
        li t0, -10
        li t1, 10
        blt t0, t1, b3_pass
        j fail
    b3_pass:

        li a0, 5
        bge t1, t0, b4_pass
        j fail
    b4_pass:

        li a0, 6
        li t0, 5
        li t1, 10
        bltu t0, t1, b5_pass
        j fail
    b5_pass:

        li a0, 7
        bgeu t1, t0, b6_pass
        j fail
    b6_pass:
    "#;
    run_conformance_test("rv32ui-branches", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_jumps() {
    let body = r#"
        li a0, 2
        jal ra, j1_target
        j fail
    j1_target:

        li a0, 3
        la t0, j2_target
        jalr ra, t0, 0
        j fail
    j2_target:
    "#;
    run_conformance_test("rv32ui-jumps", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_loads_stores() {
    let body = r#"
        li a0, 2
        la s0, data_buf
        li t0, 0x12345678
        sw t0, 0(s0)
        lw t1, 0(s0)
        bne t0, t1, fail

        li a0, 3
        li t0, 0x8a
        sb t0, 4(s0)
        lb t1, 4(s0)
        li t2, 0xffffff8a
        bne t1, t2, fail
        lbu t3, 4(s0)
        li t4, 0x0000008a
        bne t3, t4, fail

        li a0, 4
        li t0, 0x8123
        sh t0, 8(s0)
        lh t1, 8(s0)
        li t2, 0xffff8123
        bne t1, t2, fail
        lhu t3, 8(s0)
        li t4, 0x00008123
        bne t3, t4, fail
        j pass

    data_buf:
        .zero 32
    "#;
    run_conformance_test("rv32ui-loads-stores", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32ui_fence() {
    let body = r#"
        fence
        fence.i
    "#;
    run_conformance_test("rv32ui-fence", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32um_mul() {
    let body = r#"
        li a0, 2
        li t0, 123
        li t1, 456
        mul t2, t0, t1
        li t3, 56088
        bne t2, t3, fail

        li a0, 3
        li t0, -123456789
        li t1, 987654321
        mulh t2, t0, t1
        li t3, -28389653
        bne t2, t3, fail

        li a0, 4
        li t0, 0x12345678
        li t1, 0x9abcdef0
        mulhu t2, t0, t1
        li t3, 0x0b00ea4e
        bne t2, t3, fail

        # test 5: mulhsu (signed * unsigned)
        li a0, 5
        li t0, -100
        li t1, 200
        mulhsu t2, t0, t1
        li t3, -1
        bne t2, t3, fail
    "#;
    run_conformance_test("rv32um-mul", &generate_test_framework(body));
}

#[test]
fn test_conformance_rv32um_div_rem() {
    let body = r#"
        li a0, 2
        li t0, 100
        li t1, 7
        div t2, t0, t1
        li t3, 14
        bne t2, t3, fail

        li a0, 3
        rem t2, t0, t1
        li t3, 2
        bne t2, t3, fail

        li a0, 4
        li t0, 0x80000000
        li t1, 2
        divu t2, t0, t1
        li t3, 0x40000000
        bne t2, t3, fail

        li a0, 5
        remu t2, t0, t1
        li t3, 0
        bne t2, t3, fail

        li a0, 6
        div t2, t0, zero
        li t3, -1
        bne t2, t3, fail

        li a0, 7
        rem t2, t0, zero
        bne t2, t0, fail

        li a0, 8
        divu t2, t0, zero
        li t3, 0xffffffff
        bne t2, t3, fail

        li a0, 9
        remu t2, t0, zero
        bne t2, t0, fail

        li a0, 10
        lui t0, 0x80000
        li t1, -1
        div t2, t0, t1
        bne t2, t0, fail
        rem t3, t0, t1
        bne t3, zero, fail
    "#;
    run_conformance_test("rv32um-div-rem", &generate_test_framework(body));
}
